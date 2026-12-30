use crate::models::Kind;
use bendy::decoding::Decoder;
use md5::{Digest, Md5};
use reqwest::Url;
use serde::Deserialize;
use sha1::Sha1;
use std::{fs::File, io::Read, path::Path};

#[derive(Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "lowercase")]
pub enum Source {
    Link(String),
    File(String),
}

pub fn http_url(value: &str) -> Result<Url, String> {
    let url = Url::parse(value).map_err(|_| "Invalid HTTP or HTTPS URL.")?;
    if !matches!(url.scheme(), "http" | "https") || url.host().is_none() {
        return Err("Use an HTTP or HTTPS URL.".into());
    }
    Ok(url)
}
pub fn file(kind: Kind, path: &str) -> Result<(String, Vec<u8>), String> {
    let p = Path::new(path);
    let ext = match kind {
        Kind::Torrents => "torrent",
        Kind::Usenet => "nzb",
        Kind::Webdl => return Err("WebDL requires a URL.".into()),
    };
    if !p.is_absolute()
        || !p
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case(ext))
        || !p.is_file()
    {
        return Err(format!("Choose a local .{ext} file."));
    }
    let mut buf = Vec::new();
    const MAX: u64 = 32 * 1024 * 1024;
    File::open(p)
        .and_then(|f| f.take(MAX + 1).read_to_end(&mut buf))
        .map_err(|_| "Cannot read the selected file.")?;
    if buf.len() as u64 > MAX {
        return Err("Metadata file exceeds 32 MiB.".into());
    }
    Ok((
        p.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
        buf,
    ))
}
pub fn magnet(s: &str) -> Result<Url, String> {
    Url::parse(s)
        .ok()
        .filter(|u| {
            u.scheme() == "magnet"
                && u.query_pairs()
                    .any(|(k, v)| k == "xt" && v.starts_with("urn:"))
        })
        .ok_or("Enter a magnet link.".into())
}
pub fn hash(kind: Kind, source: &Source) -> Result<String, String> {
    let bad = "Cannot determine the torrent info hash.";
    match (kind, source) {
        (Kind::Torrents, Source::Link(s)) => {
            let u = magnet(s)?;
            for (k, v) in u.query_pairs() {
                if k == "xt" {
                    if let Some(h) = v.strip_prefix("urn:btih:") {
                        if h.len() == 40 && h.bytes().all(|v| v.is_ascii_hexdigit()) {
                            return Ok(h.to_ascii_lowercase());
                        }
                        if h.len() == 32 {
                            if let Ok(bytes) = data_encoding::BASE32_NOPAD
                                .decode(h.to_ascii_uppercase().as_bytes())
                            {
                                return Ok(data_encoding::HEXLOWER.encode(&bytes));
                            }
                        }
                    }
                }
            }
            Err("Cache check requires a v1 or hybrid torrent info hash.".into())
        }
        (Kind::Torrents, Source::File(p)) => {
            let (_, bytes) = file(kind, p)?;
            let mut decoder = Decoder::new(&bytes);
            let mut dict = decoder
                .next_object()
                .map_err(|_| bad)?
                .ok_or(bad)?
                .try_into_dictionary()
                .map_err(|_| bad)?;
            while let Some((k, v)) = dict.next_pair().map_err(|_| bad)? {
                if k == b"info" {
                    let info = v.try_into_dictionary().map_err(|_| bad)?;
                    let raw = info.into_raw().map_err(|_| bad)?;
                    let mut check = Decoder::new(raw);
                    let mut fields = check
                        .next_object()
                        .map_err(|_| bad)?
                        .ok_or(bad)?
                        .try_into_dictionary()
                        .map_err(|_| bad)?;
                    while let Some((key, _)) = fields.next_pair().map_err(|_| bad)? {
                        if key == b"pieces" {
                            return Ok(data_encoding::HEXLOWER.encode(&Sha1::digest(raw)));
                        }
                    }
                    return Err("Cache check requires a v1 or hybrid torrent info hash.".into());
                }
            }
            Err(bad.into())
        }
        (_, Source::Link(s)) => {
            http_url(s)?;
            Ok(data_encoding::HEXLOWER.encode(&Md5::digest(s.as_bytes())))
        }
        (_, Source::File(p)) => Ok(data_encoding::HEXLOWER.encode(&Md5::digest(file(kind, p)?.1))),
    }
}
