use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Torrents,
    Webdl,
    Usenet,
}

impl Kind {
    pub fn section(self) -> &'static str {
        match self {
            Self::Torrents => "torrents",
            Self::Webdl => "webdl",
            Self::Usenet => "usenet",
        }
    }
    pub fn queue_type(self) -> &'static str {
        match self {
            Self::Torrents => "torrent",
            k => k.section(),
        }
    }
    pub fn create(self) -> &'static str {
        match self {
            Self::Torrents => "createtorrent",
            Self::Webdl => "createwebdownload",
            Self::Usenet => "createusenetdownload",
        }
    }
    pub fn control(self) -> &'static str {
        match self {
            Self::Torrents => "controltorrent",
            Self::Webdl => "controlwebdownload",
            Self::Usenet => "controlusenetdownload",
        }
    }
    pub fn control_id(self) -> &'static str {
        match self {
            Self::Torrents => "torrent_id",
            Self::Webdl => "webdl_id",
            Self::Usenet => "usenet_id",
        }
    }
    pub fn link_id(self) -> &'static str {
        match self {
            Self::Webdl => "web_id",
            k => k.control_id(),
        }
    }
}

#[derive(Deserialize, Serialize, Default)]
#[serde(default)]
pub struct TaskFile {
    pub id: Option<u64>,
    pub name: Option<String>,
    pub short_name: Option<String>,
    pub size: Option<u64>,
}

#[derive(Deserialize, Serialize, Default)]
#[serde(default)]
pub struct Task {
    pub id: Option<u64>,
    pub name: Option<String>,
    pub name_override: Option<String>,
    pub size: Option<u64>,
    pub download_state: Option<String>,
    pub progress: Option<f64>,
    pub download_speed: Option<f64>,
    pub active: Option<bool>,
    pub eta: Option<f64>,
    pub cached: Option<bool>,
    pub download_finished: Option<bool>,
    pub download_present: Option<bool>,
    pub files: Option<Vec<Option<TaskFile>>>,
    pub created_at: Option<String>,
    #[serde(skip_deserializing)]
    pub queued: bool,
}

#[derive(Deserialize, Serialize, Default)]
#[serde(default)]
pub struct Account {
    pub plan: Option<u64>,
    pub is_subscribed: Option<bool>,
    pub premium_expires_at: Option<String>,
}
#[derive(Deserialize, Serialize, Default)]
#[serde(default)]
pub struct Usage {
    pub total_downloaded: Option<u64>,
    pub airlock_storage_limit: Option<u64>,
}

#[derive(Deserialize)]
pub struct Selection {
    pub kind: Kind,
    pub id: u64,
    pub file_id: Option<u64>,
}
