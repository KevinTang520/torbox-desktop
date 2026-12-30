use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::PathBuf, sync::Mutex};
use tauri::State;

#[derive(Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct Settings {
    pub interval: u64,
    pub paused: bool,
    pub tray_pause: bool,
    pub exit_on_close: bool,
    pub player: String,
    pub aria2: String,
    pub directory: String,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            interval: 25,
            paused: false,
            tray_pause: true,
            exit_on_close: false,
            player: String::new(),
            aria2: String::new(),
            directory: String::new(),
        }
    }
}
pub struct Config {
    path: PathBuf,
    pub settings: Mutex<Settings>,
}
impl Config {
    pub fn load(dir: PathBuf) -> Result<Self, Box<dyn std::error::Error>> {
        fs::create_dir_all(&dir)?;
        let path = dir.join("settings.json");
        let settings = match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Settings::default(),
            Err(e) => return Err(e.into()),
        };
        Ok(Self {
            path,
            settings: Mutex::new(settings),
        })
    }
}
#[tauri::command]
pub fn preferences(config: State<Config>) -> Settings {
    config.settings.lock().unwrap().clone()
}
#[tauri::command]
pub fn save_preferences(config: State<Config>, settings: Settings) -> Result<(), String> {
    if !(5..=3600).contains(&settings.interval) {
        return Err("Choose a polling interval between 5 and 3600 seconds.".into());
    }
    let mut saved = config.settings.lock().unwrap();
    let mut tmp = tempfile::NamedTempFile::new_in(config.path.parent().unwrap())
        .map_err(|_| "Cannot write settings.")?;
    serde_json::to_writer_pretty(&mut tmp, &settings).map_err(|_| "Cannot write settings.")?;
    tmp.flush()
        .and_then(|_| tmp.as_file().sync_all())
        .map_err(|_| "Cannot write settings.")?;
    tmp.persist(&config.path)
        .map_err(|_| "Cannot save settings.")?;
    *saved = settings;
    Ok(())
}
