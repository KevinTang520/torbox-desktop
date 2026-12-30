use crate::credentials;
use data_encoding::{BASE64, HEXLOWER};
use reqwest::Client;
use ring::{digest, signature};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::Path, process::Command, sync::Mutex, time::Duration};
use tauri::{AppHandle, Emitter, State};

const REPO: &str = "KevinTang520/torbox-desktop";
const INVALID: &str = "Update verification failed. Your current version is still installed.";
const NETWORK: &str = "Cannot reach GitHub. Check your connection and try again.";
const INSTALL: &str = "Could not install the update. Check disk space and folder permissions.";
const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
}
#[derive(Deserialize)]
struct Signed {
    payload: String,
    signature: String,
}
#[derive(Deserialize, Clone)]
struct Manifest {
    tag: String,
    portable: String,
    setup: String,
}
#[derive(Serialize)]
pub struct Check {
    current: String,
    available: Option<String>,
    installed: bool,
}

pub struct Updates {
    client: Client,
    pending: Mutex<Option<Manifest>>,
    busy: Mutex<bool>,
}
impl Updates {
    pub fn new() -> reqwest::Result<Self> {
        let client = Client::builder()
            .https_only(true)
            .user_agent(concat!("TorBoxDesktop/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(120))
            .connect_timeout(Duration::from_secs(12))
            .redirect(reqwest::redirect::Policy::custom(|attempt| {
                let host = attempt.url().host_str().unwrap_or("");
                if attempt.previous().len() < 5
                    && attempt.url().scheme() == "https"
                    && matches!(
                        host,
                        "github.com"
                            | "release-assets.githubusercontent.com"
                            | "objects.githubusercontent.com"
                            | "api.github.com"
                    )
                {
                    attempt.follow()
                } else {
                    attempt.stop()
                }
            }))
            .build()?;
        Ok(Self {
            client,
            pending: Mutex::new(None),
            busy: Mutex::new(false),
        })
    }
    async fn get(
        &self,
        url: String,
        limit: usize,
        progress: Option<&AppHandle>,
    ) -> Result<Vec<u8>, String> {
        let mut response = self.client.get(url).send().await.map_err(|_| NETWORK)?;
        if matches!(response.status().as_u16(), 403 | 429) {
            return Err("GitHub request limit reached. Try again later.".into());
        }
        if !response.status().is_success() {
            return Err(format!(
                "GitHub returned HTTP {}.",
                response.status().as_u16()
            ));
        }
        let size = response.content_length().unwrap_or(0);
        if size > limit as u64 {
            return Err(INVALID.into());
        }
        let mut data = Vec::new();
        let mut last = 0;
        while let Some(chunk) = response.chunk().await.map_err(|_| NETWORK)? {
            if chunk.len() > limit - data.len() {
                return Err(INVALID.into());
            }
            data.extend_from_slice(&chunk);
            if let Some(app) = progress {
                if size > 0 {
                    let pct = (100 * data.len() as u64 / size).min(100);
                    if pct > last {
                        last = pct;
                        let _ = app.emit("update-progress", pct);
                    }
                }
            }
        }
        Ok(data)
    }
}
pub fn sha256(data: &[u8]) -> String {
    HEXLOWER.encode(digest::digest(&digest::SHA256, data).as_ref())
}
fn version(tag: &str) -> Option<Version> {
    let raw = tag.strip_prefix('v')?;
    let v = Version::parse(raw.strip_suffix("-beta").unwrap_or(raw)).ok()?;
    (v.pre.is_empty() && v.build.is_empty()).then_some(v)
}
fn verify(data: &[u8], tag: &str) -> Result<Manifest, String> {
    let outer: Signed = serde_json::from_slice(data).map_err(|_| INVALID)?;
    let public = BASE64
        .decode(include_str!("../update.pub").trim().as_bytes())
        .map_err(|_| INVALID)?;
    let sig = BASE64
        .decode(outer.signature.as_bytes())
        .map_err(|_| INVALID)?;
    signature::UnparsedPublicKey::new(&signature::ECDSA_P256_SHA256_FIXED, public)
        .verify(outer.payload.as_bytes(), &sig)
        .map_err(|_| INVALID)?;
    let m: Manifest = serde_json::from_str(&outer.payload).map_err(|_| INVALID)?;
    if m.tag != tag
        || version(tag).is_none()
        || [&m.portable, &m.setup]
            .iter()
            .any(|hash| hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return Err(INVALID.into());
    }
    Ok(m)
}
fn url(tag: &str, file: &str) -> String {
    format!("https://github.com/{REPO}/releases/download/{tag}/{file}")
}
fn installed(path: &Path) -> bool {
    path.with_file_name("torbox-install.id").is_file()
        && path.with_file_name("uninstall.exe").is_file()
        && path.file_name().is_some_and(|s| s == "torbox-desktop.exe")
}

#[tauri::command]
pub async fn check_updates(state: State<'_, Updates>) -> Result<Check, String> {
    let bytes = state
        .get(
            format!("https://api.github.com/repos/{REPO}/releases?per_page=30"),
            2_000_000,
            None,
        )
        .await?;
    let releases: Vec<Release> = serde_json::from_slice(&bytes).map_err(|_| INVALID)?;
    let current = Version::parse(VERSION).map_err(|_| INVALID)?;
    let newest = releases
        .into_iter()
        .filter(|r| !r.draft)
        .filter_map(|r| Some((version(&r.tag_name)?, r.tag_name)))
        .filter(|(v, _)| v > &current)
        .max_by_key(|(v, tag)| (v.clone(), !tag.ends_with("-beta")));
    let manifest = if let Some((_, tag)) = newest {
        let data = state.get(url(&tag, "update.json"), 16384, None).await?;
        Some(verify(&data, &tag)?)
    } else {
        None
    };
    let available = manifest.as_ref().map(|m| m.tag.clone());
    *state.pending.lock().unwrap() = manifest;
    Ok(Check {
        current: VERSION.into(),
        available,
        installed: installed(&std::env::current_exe().map_err(|_| INSTALL)?),
    })
}
#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    state: State<'_, Updates>,
    tag: String,
) -> Result<(), String> {
    {
        let mut busy = state.busy.lock().unwrap();
        if *busy {
            return Err("An update is already in progress.".into());
        }
        *busy = true;
    }
    let result = apply(&app, &state, &tag).await;
    *state.busy.lock().unwrap() = false;
    result
}
async fn apply(app: &AppHandle, state: &Updates, tag: &str) -> Result<(), String> {
    let m = state
        .pending
        .lock()
        .unwrap()
        .clone()
        .filter(|m| m.tag == tag)
        .ok_or("Check for updates again.")?;
    let v = version(tag).ok_or(INVALID)?;
    if v <= Version::parse(VERSION).map_err(|_| INVALID)? {
        return Err(INVALID.into());
    }
    let exe = std::env::current_exe().map_err(|_| INSTALL)?;
    let setup = installed(&exe);
    let kind = if setup { "setup" } else { "portable" };
    let filename = format!("TorBox-Desktop-{v}-x64-{kind}.exe");
    let data = state
        .get(url(tag, &filename), 128 * 1024 * 1024, Some(app))
        .await?;
    let expected = if setup { &m.setup } else { &m.portable };
    if &sha256(&data) != expected || !data.starts_with(b"MZ") {
        return Err(INVALID.into());
    }
    let folder = if setup {
        std::env::temp_dir()
    } else {
        exe.parent().ok_or(INSTALL)?.to_path_buf()
    };
    let mut tmp = tempfile::Builder::new()
        .prefix("TorBox-update-")
        .suffix(".exe")
        .tempfile_in(folder)
        .map_err(|_| INSTALL)?;
    tmp.write_all(&data)
        .and_then(|_| tmp.as_file().sync_all())
        .map_err(|_| INSTALL)?;
    let staged = tmp.into_temp_path();
    if sha256(&fs::read(&staged).map_err(|_| INSTALL)?) != *expected {
        return Err(INVALID.into());
    }
    credentials::prepare_update(&exe, &m.portable)?;
    if setup {
        let path = staged.keep().map_err(|_| INSTALL)?;
        if Command::new(&path)
            .args(["/P", "/UPDATE", "/R"])
            .spawn()
            .is_err()
        {
            let _ = fs::remove_file(path);
            return Err(INSTALL.into());
        }
        app.exit(0);
    } else {
        if self_replace::self_replace(&staged).is_err() {
            if exe.exists() {
                return Err(INSTALL.into());
            }
            staged.persist_noclobber(&exe).map_err(|_| INSTALL)?;
        } else {
            drop(staged)
        }
        app.request_restart();
    }
    Ok(())
}

// Used by the maintainer build before replacing an existing local portable copy.
pub fn prepare_local_release() -> Result<(), String> {
    let project = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or(INSTALL)?;
    let release = project.join("src-tauri/target/release");
    let data = fs::read(release.join("update.json")).map_err(|_| INVALID)?;
    let m = verify(&data, &format!("v{VERSION}-beta"))?;
    if sha256(&fs::read(release.join("torbox-desktop.exe")).map_err(|_| INSTALL)?) != m.portable {
        return Err(INVALID.into());
    }
    let dest = project.join("TorBox Desktop.exe");
    if dest.exists() {
        credentials::prepare_update(&dest, &m.portable)?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filters_tags_and_compares_numerically() {
        assert!(version("v0.10.0-beta") > version("v0.3.0"));
        assert!(version("v0.3.0-alpha").is_none());
        assert!(version("v1.0.0/other").is_none());
    }
    #[test]
    fn signed_manifest_matches_release() {
        let Some(path) = std::env::var_os("TORBOX_SIGNED_TEST_MANIFEST") else {
            return;
        };
        let bytes = fs::read(path).unwrap();
        let tag = format!("v{VERSION}-beta");
        assert!(verify(&bytes, &tag).is_ok());
        assert!(verify(&bytes, "v99.0.0").is_err());
        let mut tampered: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        tampered["payload"] = serde_json::json!("modified");
        assert!(verify(&serde_json::to_vec(&tampered).unwrap(), &tag).is_err());
    }
}
