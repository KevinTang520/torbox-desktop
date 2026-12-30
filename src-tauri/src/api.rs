use crate::{
    config::Config,
    launcher,
    models::*,
    rate_limit::{Limiter, Rate},
    source::{self, Source},
};
use reqwest::{multipart, Client, RequestBuilder, StatusCode};
use serde::{de::DeserializeOwned, Deserialize};
use serde_json::{json, Value};
use std::time::Duration;
use tauri::{AppHandle, Emitter, State};

const BASE: &str = "https://api.torbox.app/v1/api/";
pub struct Api {
    client: Client,
    limiter: Limiter,
}
impl Api {
    pub fn new() -> reqwest::Result<Self> {
        Ok(Self {
            client: Client::builder()
                .https_only(true)
                .redirect(reqwest::redirect::Policy::none())
                .retry(reqwest::retry::never())
                .connect_timeout(Duration::from_secs(10))
                .timeout(Duration::from_secs(45))
                .user_agent(concat!("TorBoxDesktop/", env!("CARGO_PKG_VERSION")))
                .build()?,
            limiter: Limiter::default(),
        })
    }
    fn url(kind: Kind, action: &str) -> String {
        format!("{BASE}{}/{action}", kind.section())
    }
    async fn request(
        &self,
        app: &AppHandle,
        req: RequestBuilder,
        key: &str,
    ) -> Result<Value, String> {
        self.limiter.ready()?;
        let res = req.bearer_auth(key).send().await.map_err(|e| {
            if e.is_timeout() {
                "Request timed out."
            } else {
                "Network unavailable. Check your connection."
            }
        })?;
        let status = res.status();
        let headers = res.headers().clone();
        let limited = status == StatusCode::TOO_MANY_REQUESTS;
        let rate = self.limiter.update(&headers, limited);
        let _ = app.emit("api-rate", rate);
        if limited {
            return Err("RATE_LIMIT".into());
        }
        if status == StatusCode::UNAUTHORIZED {
            return Err("UNAUTHORIZED".into());
        }
        let body = res.json::<Envelope>().await.map_err(|_| {
            format!(
                "TorBox returned an unreadable response (HTTP {}).",
                status.as_u16()
            )
        })?;
        if body.error.as_deref() == Some("RATE_LIMIT_EXCEEDED") {
            let _ = app.emit("api-rate", self.limiter.update(&headers, true));
            return Err("RATE_LIMIT".into());
        }
        if !status.is_success() || body.success != Some(true) {
            return Err(match status.as_u16() {
                403 => "Access denied by TorBox.".into(),
                404 => "Task or file not found.".into(),
                _ => format!("TorBox declined the request (HTTP {}).", status.as_u16()),
            });
        }
        Ok(body.data.unwrap_or(Value::Null))
    }
    async fn link(&self, app: &AppHandle, s: &Selection) -> Result<String, String> {
        let key = crate::credentials::key()?;
        let mut req = self
            .client
            .get(Self::url(s.kind, "requestdl"))
            .query(&[("token", key.as_str()), ("redirect", "false")])
            .query(&[(s.kind.link_id(), s.id)]);
        req = if let Some(id) = s.file_id {
            req.query(&[("file_id", id)])
        } else {
            req.query(&[("zip_link", true)])
        };
        let url: String = parse(self.request(app, req, &key).await?)?;
        source::http_url(&url)?;
        Ok(url)
    }
}
#[derive(Default, Deserialize)]
#[serde(default)]
struct Envelope {
    success: Option<bool>,
    error: Option<String>,
    data: Option<Value>,
}
fn parse<T: DeserializeOwned>(value: Value) -> Result<T, String> {
    serde_json::from_value(value).map_err(|_| "Unexpected TorBox response format.".into())
}

#[tauri::command]
pub fn rate_state(api: State<Api>) -> Rate {
    api.limiter.snapshot()
}
async fn account(app: &AppHandle, api: &Api, key: &str) -> Result<Account, String> {
    let req = api
        .client
        .get(format!("{BASE}user/me"))
        .query(&[("settings", false)]);
    parse(api.request(app, req, key).await?)
}

#[tauri::command]
pub async fn test_connection(app: AppHandle, api: State<'_, Api>) -> Result<Account, String> {
    account(&app, &api, &crate::credentials::key()?).await
}

#[tauri::command]
pub async fn save_key(
    app: AppHandle,
    api: State<'_, Api>,
    value: String,
) -> Result<Account, String> {
    let value = zeroize::Zeroizing::new(value);
    let key = value.trim();
    crate::credentials::validate(key)?;
    let verified = account(&app, &api, key).await?;
    crate::credentials::save_verified(key)?;
    Ok(verified)
}
#[tauri::command]
pub async fn usage(app: AppHandle, api: State<'_, Api>) -> Result<Usage, String> {
    let v = api
        .request(
            &app,
            api.client
                .get(format!("{BASE}user/stats"))
                .query(&[("general", true), ("bandwidth", false)]),
            &crate::credentials::key()?,
        )
        .await?;
    match v.get("general") {
        Some(v) if !v.is_null() => parse(v.clone()),
        _ => Ok(Usage::default()),
    }
}
#[tauri::command]
pub async fn tasks(
    app: AppHandle,
    api: State<'_, Api>,
    kind: Kind,
    fresh: Option<bool>,
) -> Result<Vec<Task>, String> {
    const PAGE: usize = 1000;
    let key = crate::credentials::key()?;
    let mut rows = Vec::new();
    for queued in [false, true] {
        let mut offset = 0;
        loop {
            let req = if queued {
                api.client
                    .get(format!("{BASE}queued/getqueued"))
                    .query(&[("type", kind.queue_type())])
            } else {
                api.client
                    .get(Api::url(kind, "mylist"))
                    .query(&[("files", true)])
            };
            let data = api
                .request(
                    &app,
                    req.query(&[("bypass_cache", fresh.unwrap_or(false))])
                        .query(&[("offset", offset), ("limit", PAGE)]),
                    &key,
                )
                .await?;
            let page = match data {
                Value::Array(v) => v,
                Value::Null => vec![],
                v @ Value::Object(_) => vec![v],
                _ => return Err("Unexpected task list format.".into()),
            };
            let count = page.len();
            for v in page.into_iter().filter(|v| !v.is_null()) {
                let mut t: Task = parse(v)?;
                t.queued = queued;
                rows.push(t)
            }
            if count < PAGE {
                break;
            }
            offset += count;
        }
    }
    Ok(rows)
}
#[tauri::command]
pub async fn check_cache(
    app: AppHandle,
    api: State<'_, Api>,
    kind: Kind,
    source: Source,
) -> Result<bool, String> {
    api.limiter.ready()?;
    let hash = source::hash(kind, &source)?;
    let req = api
        .client
        .post(Api::url(kind, "checkcached"))
        .query(&[("format", "list")])
        .json(&json!({"hashes":[hash]}));
    let data = api.request(&app, req, &crate::credentials::key()?).await?;
    let list = data.as_array().ok_or("Unexpected cache response.")?;
    Ok(list.iter().any(|x| {
        x.get("hash")
            .and_then(Value::as_str)
            .is_some_and(|s| s.eq_ignore_ascii_case(&hash))
    }))
}
#[tauri::command]
pub async fn create_task(
    app: AppHandle,
    api: State<'_, Api>,
    kind: Kind,
    source: Source,
    cached_only: bool,
) -> Result<(), String> {
    api.limiter.ready()?;
    let req = api.client.post(Api::url(kind, kind.create()));
    let req = match (kind, source) {
        (Kind::Webdl, Source::Link(s)) => {
            source::http_url(&s)?;
            req.form(&[("link", s), ("add_only_if_cached", cached_only.to_string())])
        }
        (_, input) => {
            let form = multipart::Form::new().text("add_only_if_cached", cached_only.to_string());
            let form = match input {
                Source::File(path) => {
                    let (name, bytes) = source::file(kind, &path)?;
                    form.part("file", multipart::Part::bytes(bytes).file_name(name))
                }
                Source::Link(s) => match kind {
                    Kind::Torrents => {
                        source::magnet(&s)?;
                        form.text("magnet", s)
                    }
                    _ => {
                        source::http_url(&s)?;
                        form.text("link", s)
                    }
                },
            };
            req.multipart(form)
        }
    };
    api.request(&app, req, &crate::credentials::key()?)
        .await
        .map(|_| ())
}
#[tauri::command]
pub async fn control_task(
    app: AppHandle,
    api: State<'_, Api>,
    kind: Kind,
    id: u64,
    queued: bool,
    operation: String,
) -> Result<(), String> {
    if operation != "delete" && !(queued && operation == "start") {
        return Err("Unsupported task operation.".into());
    }
    let (url, field) = if queued {
        (format!("{BASE}queued/controlqueued"), "queued_id")
    } else {
        (Api::url(kind, kind.control()), kind.control_id())
    };
    api.request(
        &app,
        api.client
            .post(url)
            .json(&json!({(field):id,"operation":operation,"all":false})),
        &crate::credentials::key()?,
    )
    .await
    .map(|_| ())
}
#[tauri::command]
pub async fn direct_link(
    app: AppHandle,
    api: State<'_, Api>,
    selection: Selection,
) -> Result<String, String> {
    api.link(&app, &selection).await
}
#[tauri::command]
pub async fn open_in_player(
    app: AppHandle,
    api: State<'_, Api>,
    config: State<'_, Config>,
    selection: Selection,
) -> Result<(), String> {
    let url = api.link(&app, &selection).await?;
    launcher::player(&config.settings.lock().unwrap(), &url)
}
#[tauri::command]
pub async fn send_to_aria2(
    app: AppHandle,
    api: State<'_, Api>,
    config: State<'_, Config>,
    selection: Selection,
    suggested_name: String,
) -> Result<(), String> {
    let url = api.link(&app, &selection).await?;
    launcher::aria2(&config.settings.lock().unwrap(), &url, &suggested_name)
}
