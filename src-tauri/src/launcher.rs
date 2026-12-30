use crate::{config::Settings, source::http_url};
use std::{ffi::OsStr, os::windows::process::CommandExt, path::Path, process::Command};

fn executable(path: &str) -> Result<&Path, String> {
    let p = Path::new(path);
    if !p.is_absolute()
        || !p.is_file()
        || !p
            .extension()
            .and_then(OsStr::to_str)
            .is_some_and(|s| s.eq_ignore_ascii_case("exe"))
    {
        return Err("Choose an existing executable in Settings.".into());
    }
    Ok(p)
}
fn filename(value: &str) -> String {
    let clean: String = value
        .chars()
        .filter(|c| !c.is_control() && !r#"<>:"/\|?*"#.contains(*c))
        .scan(0, |count, c| {
            *count += c.len_utf16();
            (*count <= 200).then_some(c)
        })
        .collect();
    let clean = clean.trim().trim_end_matches([' ', '.']);
    let stem = clean
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end()
        .to_uppercase();
    let reserved = matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ["COM", "LPT"].iter().any(|p| {
        stem.strip_prefix(p).is_some_and(|tail| {
            tail.len() == 1 && tail.as_bytes()[0].is_ascii_digit()
                || matches!(tail, "¹" | "²" | "³")
        })
    });
    if reserved {
        format!("_{clean}")
    } else {
        clean.into()
    }
}
pub fn player(settings: &Settings, url: &str) -> Result<(), String> {
    http_url(url)?;
    Command::new(executable(&settings.player)?)
        .args([url])
        .spawn()
        .map(|_| ())
        .map_err(|_| "Cannot start the player.".into())
}
pub fn aria2(settings: &Settings, url: &str, name: &str) -> Result<(), String> {
    http_url(url)?;
    let dir = Path::new(&settings.directory);
    if !dir.is_absolute() || !dir.is_dir() {
        return Err("Choose a download directory in Settings.".into());
    }
    let mut cmd = Command::new(executable(&settings.aria2)?);
    cmd.creation_flags(0x10).args([
        "--dir",
        &settings.directory,
        "--auto-file-renaming=true",
        "--allow-overwrite=false",
        "--download-result=hide",
        "--summary-interval=0",
        "--show-console-readout=true",
        "--console-log-level=warn",
    ]);
    let name = filename(name);
    if !name.is_empty() {
        cmd.args(["-o", &name]);
    }
    cmd.args(["--", url])
        .spawn()
        .map(|_| ())
        .map_err(|_| "Cannot start aria2.".into())
}

#[cfg(test)]
mod tests {
    use super::filename;
    #[test]
    fn output_names_are_single_windows_path_components() {
        for input in ["../dir/file", r"..\dir\file", "t<e>st:1", "x\ny"] {
            let result = filename(input);
            assert!(!result
                .chars()
                .any(|c| c.is_control() || r#"<>:"/\|?*"#.contains(c)));
        }
        assert_eq!(filename(" .:/ "), "");
        assert_eq!(filename("NUL.txt"), "_NUL.txt");
        assert_eq!(filename("LPT².mkv"), "_LPT².mkv");
        assert_eq!(filename("movie.mkv"), "movie.mkv");
    }
}
