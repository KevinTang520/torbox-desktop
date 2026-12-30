use std::{fs, path::Path};
use tauri::{AppHandle, Manager};
use windows::{
    core::{Interface, HSTRING},
    Win32::{
        System::Com::{
            CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER,
            COINIT_APARTMENTTHREADED,
        },
        UI::Shell::{IShellLinkW, ShellLink},
    },
};

fn link(exe: &Path, destination: &Path) -> windows::core::Result<()> {
    // The caller runs this on a dedicated STA thread. Drop the COM interfaces before uninitializing it.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let result = (|| {
            let item: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            let target = HSTRING::from(exe.as_os_str());
            item.SetPath(&target)?;
            item.SetIconLocation(&target, 0)?;
            if let Some(dir) = exe.parent() {
                item.SetWorkingDirectory(&HSTRING::from(dir.as_os_str()))?;
            }
            let file: IPersistFile = item.cast()?;
            file.Save(&HSTRING::from(destination.as_os_str()), true)
        })();
        CoUninitialize();
        result
    }
}

fn create(app: &AppHandle, manual: bool) -> Result<(), String> {
    let fail = "Could not create the desktop shortcut.";
    let exe = std::env::current_exe().map_err(|_| fail)?;
    let desktop = app.path().desktop_dir().map_err(|_| fail)?;
    let target = desktop.join("TorBox Desktop.lnk");
    let flag = app
        .path()
        .app_local_data_dir()
        .map_err(|_| fail)?
        .join("shortcut-created");
    if !manual && (flag.exists() || target.exists() || exe.parent() == Some(desktop.as_path())) {
        return Ok(());
    }
    let parent = flag.parent().ok_or(fail)?;
    fs::create_dir_all(parent).map_err(|_| fail)?;
    if target.exists() && manual {
        return Err(
            "A TorBox Desktop shortcut already exists. Remove it before creating another.".into(),
        );
    }
    std::thread::spawn(move || link(&exe, &target))
        .join()
        .map_err(|_| fail)?
        .map_err(|_| fail)?;
    fs::write(flag, b"1").map_err(|_| fail.into())
}
pub fn first_run(app: &AppHandle) {
    if !cfg!(debug_assertions) {
        let _ = create(app, false);
    }
}
#[tauri::command]
pub fn desktop_shortcut(app: AppHandle) -> Result<(), String> {
    create(&app, true)
}
