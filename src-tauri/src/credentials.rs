use keyring::{Entry, Error};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    os::windows::io::AsRawHandle,
    path::Path,
};
use windows_sys::Win32::{
    Security::Credentials::{
        CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC,
    },
    Storage::FileSystem::{GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION},
};
use zeroize::Zeroizing;

const SERVICE: &str = "app.local.torboxdesktop";
#[derive(Serialize, Deserialize)]
struct Binding {
    installation: String,
    value: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pending: Option<Transition>,
}
#[derive(Serialize, Deserialize)]
struct Transition {
    path_hash: String,
    executable_hash: String,
    expires: u64,
}

fn identity(path: &Path) -> Result<String, String> {
    let fail = "Cannot identify this executable.";
    let file = File::open(path).map_err(|_| fail)?;
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // The handle stays open throughout the native call.
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0 {
        return Err(fail.into());
    }
    let marker = path.with_file_name("torbox-install.id");
    let install = match fs::read_to_string(marker) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(_) => return Err("Cannot read the installation identifier.".into()),
    };
    Ok(format!(
        "{:x}-{:x}-{:x}-{:x}-{:x}-{:x}-{:x}-{}",
        info.dwVolumeSerialNumber,
        info.nFileIndexHigh,
        info.nFileIndexLow,
        info.ftCreationTime.dwHighDateTime,
        info.ftCreationTime.dwLowDateTime,
        info.ftLastWriteTime.dwHighDateTime,
        info.ftLastWriteTime.dwLowDateTime,
        install
    ))
}
fn current() -> Result<String, String> {
    identity(&std::env::current_exe().map_err(|_| "Cannot locate executable.")?)
}
fn entry(service: &str) -> Result<Entry, String> {
    Entry::new(service, "api").map_err(|_| "Windows Credential Manager unavailable.".into())
}
fn record(service: &str) -> Result<Option<Binding>, String> {
    let bytes = match entry(service)?.get_secret() {
        Ok(b) => Zeroizing::new(b),
        Err(Error::NoEntry) => return Ok(None),
        Err(_) => return Err("Cannot read Windows credential.".into()),
    };
    // Legacy, unbound records must never authorize a new installation.
    let record: Option<Binding> = serde_json::from_slice(&bytes).ok();
    Ok(record)
}
fn read(service: &str, installation: &str) -> Result<Option<String>, String> {
    Ok(record(service)?
        .filter(|r| r.installation == installation)
        .map(|r| r.value))
}
fn save(service: &str, installation: String, value: String) -> Result<(), String> {
    write_binding(
        service,
        Binding {
            installation,
            value,
            pending: None,
        },
    )
}
fn write_binding(service: &str, binding: Binding) -> Result<(), String> {
    let mut target: Vec<u16> = format!("api.{service}").encode_utf16().chain([0]).collect();
    let mut blob =
        Zeroizing::new(serde_json::to_vec(&binding).map_err(|_| "Cannot encode credential.")?);
    let credential = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: target.as_mut_ptr(),
        CredentialBlob: blob.as_mut_ptr(),
        CredentialBlobSize: blob.len() as u32,
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        ..Default::default()
    };
    // The target and blob buffers remain live for the synchronous write.
    if unsafe { CredWriteW(&credential, 0) } == 0 {
        return Err("Cannot save local Windows credential.".into());
    }
    Ok(())
}
fn path_hash(path: &Path) -> Result<String, String> {
    let canonical = path
        .canonicalize()
        .map_err(|_| "Cannot resolve application path.")?;
    Ok(crate::updates::sha256(
        canonical.to_string_lossy().as_bytes(),
    ))
}
pub fn prepare_update(path: &Path, hash: &str) -> Result<(), String> {
    let Some(mut saved) = record(SERVICE)? else {
        return Ok(());
    };
    if saved.installation != identity(path)? {
        return Ok(());
    }
    saved.pending = Some(Transition {
        path_hash: path_hash(path)?,
        executable_hash: hash.into(),
        expires: crate::rate_limit::now() + 1800,
    });
    write_binding(SERVICE, saved)
}
fn resume(service: &str, path: &Path) -> Result<(), String> {
    let Some(mut saved) = record(service)? else {
        return Ok(());
    };
    let Some(next) = saved.pending.take() else {
        return Ok(());
    };
    if next.expires < crate::rate_limit::now() || next.path_hash != path_hash(path)? {
        return Ok(());
    }
    let data = fs::read(path).map_err(|_| "Cannot verify the updated program.")?;
    if next.executable_hash != crate::updates::sha256(&data) {
        return Ok(());
    }
    save(service, identity(path)?, saved.value)
}
pub fn finish_update() -> Result<(), String> {
    resume(
        SERVICE,
        &std::env::current_exe().map_err(|_| "Cannot locate executable.")?,
    )
}
pub fn key() -> Result<String, String> {
    read(SERVICE, &current()?)?.ok_or("NO_KEY".into())
}
#[tauri::command]
pub fn has_key() -> Result<bool, String> {
    Ok(read(SERVICE, &current()?)?.is_some())
}
pub fn validate(value: &str) -> Result<(), String> {
    let value = value.trim();
    if value.is_empty() || value.len() > 1024 || !value.bytes().all(|b| b.is_ascii_graphic()) {
        return Err("Enter a valid API key.".into());
    }
    Ok(())
}
pub fn save_verified(value: &str) -> Result<(), String> {
    save(SERVICE, current()?, value.to_owned())
}
#[tauri::command]
pub fn disconnect() -> Result<(), String> {
    match entry(SERVICE)?.delete_credential() {
        Ok(()) | Err(Error::NoEntry) => Ok(()),
        Err(_) => Err("Cannot remove local credential.".into()),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn migration_requires_both_expected_path_and_verified_content() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("client.exe");
        let other = dir.path().join("copy.exe");
        fs::write(&exe, b"before").unwrap();
        fs::write(&other, b"after").unwrap();
        let scope = format!(
            "torbox.disposable.{}",
            dir.path().file_name().unwrap().to_string_lossy()
        );
        write_binding(
            &scope,
            Binding {
                installation: "old".into(),
                value: scope.clone(),
                pending: Some(Transition {
                    path_hash: path_hash(&exe).unwrap(),
                    executable_hash: crate::updates::sha256(b"after"),
                    expires: crate::rate_limit::now() + 60,
                }),
            },
        )
        .unwrap();
        resume(&scope, &other).unwrap();
        resume(&scope, &exe).unwrap();
        assert!(read(&scope, "old").unwrap().is_some());
        fs::write(&exe, b"after").unwrap();
        resume(&scope, &exe).unwrap();
        assert!(read(&scope, &identity(&exe).unwrap()).unwrap().is_some());
        assert!(record(&scope).unwrap().unwrap().pending.is_none());
        entry(&scope).unwrap().delete_credential().unwrap();
    }
    #[test]
    fn credential_survives_process_restart() {
        const MARKER: &str = "TORBOX_DISPOSABLE_TEST_SCOPE";
        if let Ok(scope) = std::env::var(MARKER) {
            assert!(scope.starts_with("torbox.disposable."));
            assert!(read(&scope, &current().unwrap()).unwrap().as_deref() == Some(scope.as_str()));
            assert!(read(&scope, "another-install").unwrap().is_none());
            return;
        }
        let tmp = tempfile::tempdir().unwrap();
        let scope = format!(
            "torbox.disposable.{}",
            tmp.path().file_name().unwrap().to_string_lossy()
        );
        let file = tmp.path().join("first");
        fs::write(&file, b"test").unwrap();
        let copy = tmp.path().join("second");
        fs::copy(&file, &copy).unwrap();
        assert_ne!(identity(&file).unwrap(), identity(&copy).unwrap());
        save(&scope, current().unwrap(), scope.clone()).unwrap();
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "credentials::tests::credential_survives_process_restart",
            ])
            .env(MARKER, &scope)
            .status();
        entry(&scope).unwrap().delete_credential().unwrap();
        assert!(result.unwrap().success());
    }
}
