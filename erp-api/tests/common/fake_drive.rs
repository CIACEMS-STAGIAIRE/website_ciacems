//! A small stand-in for Google's token endpoint and Drive API, served on 127.0.0.1.
//! It is strict where Drive is strict: bearer token, chunk sizes, upload offsets.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use axum::{
    Json, Router,
    body::Bytes,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use erp_api::config::Config;
use serde_json::{Value, json};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

pub const EMAIL: &str = "itciacems@gmail.com";
pub const CODE: &str = "code-de-test";
pub const CLIENT_ID: &str = "client-de-test";
pub const CLIENT_SECRET: &str = "secret-de-test";
const REFRESH: &str = "refresh-de-test";
const QUANTUM: usize = 256 * 1024;

#[derive(Clone, Debug)]
pub struct FakeFile {
    pub id: String,
    pub name: String,
    pub parent: Option<String>,
    pub folder: bool,
    pub bytes: Vec<u8>,
    pub created: OffsetDateTime,
}

#[derive(Default)]
struct Inner {
    files: Vec<FakeFile>,
    uploads: HashMap<String, (String, Option<String>, Vec<u8>)>,
    next: u64,
    data_puts: usize,
    fail_put: Option<usize>,
    revoked: bool,
    /// Access tokens are `access-de-test-<generation>`; only the current one works.
    generation: u64,
    expire_after_put: Option<usize>,
    down: bool,
    base: String,
}

#[derive(Clone)]
pub struct FakeDrive {
    inner: Arc<Mutex<Inner>>,
    base: String,
}

impl FakeDrive {
    pub async fn start() -> Self {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let inner = Arc::new(Mutex::new(Inner {
            base: base.clone(),
            ..Default::default()
        }));
        let app = Router::new()
            .route("/token", post(token))
            .route("/drive/v3/about", get(about))
            .route("/drive/v3/files", get(list).post(create_folder))
            .route("/drive/v3/files/{id}", get(one).delete(remove))
            .route("/upload/drive/v3/files", post(begin).put(chunk))
            .with_state(inner.clone());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        Self { inner, base }
    }

    pub fn base_url(&self) -> &str {
        &self.base
    }

    /// Points the configuration at this fake.
    pub fn configure(&self, c: &mut Config) {
        c.google_client_id = Some(CLIENT_ID.into());
        c.google_client_secret = Some(CLIENT_SECRET.into());
        c.google_token_url = format!("{}/token", self.base);
        c.google_api_base = self.base.clone();
        c.backup_chunk_bytes = QUANTUM;
        c.backup_retry_ms = 1;
    }

    /// Stored files (not folders), oldest first.
    pub fn files(&self) -> Vec<FakeFile> {
        self.inner
            .lock()
            .unwrap()
            .files
            .iter()
            .filter(|f| !f.folder)
            .cloned()
            .collect()
    }

    pub fn folders(&self) -> Vec<FakeFile> {
        self.inner
            .lock()
            .unwrap()
            .files
            .iter()
            .filter(|f| f.folder)
            .cloned()
            .collect()
    }

    /// The n-th data PUT (1-based, counted from now) answers 503 once.
    pub fn fail_chunk_once(&self, n: usize) {
        let mut i = self.inner.lock().unwrap();
        i.fail_put = Some(i.data_puts + n);
    }

    /// Once the n-th data PUT (counted from now) is accepted, the access token
    /// expires, as Google's do after an hour.
    pub fn expire_token_after_chunk(&self, n: usize) {
        let mut i = self.inner.lock().unwrap();
        i.expire_after_put = Some(i.data_puts + n);
    }

    pub fn revoke(&self) {
        self.inner.lock().unwrap().revoked = true;
    }

    /// Every upload answers 503 while down.
    pub fn set_down(&self, down: bool) {
        self.inner.lock().unwrap().down = down;
    }

    /// A file already in `folder`, as if uploaded earlier.
    pub fn put_file(&self, folder: &str, name: &str, created: OffsetDateTime) -> String {
        let mut i = self.inner.lock().unwrap();
        i.next += 1;
        let id = format!("f{}", i.next);
        i.files.push(FakeFile {
            id: id.clone(),
            name: name.into(),
            parent: Some(folder.into()),
            folder: false,
            bytes: b"x".to_vec(),
            created,
        });
        id
    }
}

type St = State<Arc<Mutex<Inner>>>;

fn access(generation: u64) -> String {
    format!("access-de-test-{generation}")
}

fn authorized(s: &Arc<Mutex<Inner>>, h: &HeaderMap) -> bool {
    let current = format!("Bearer {}", access(s.lock().unwrap().generation));
    h.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()) == Some(current.as_str())
}

fn unauthorized() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(json!({"error": {"code": 401}})),
    )
        .into_response()
}

fn meta(f: &FakeFile) -> Value {
    json!({"id": f.id, "name": f.name, "size": f.bytes.len().to_string(), "createdTime": f.created.format(&Rfc3339).unwrap()})
}

async fn token(State(s): St, body: String) -> Response {
    let form: HashMap<String, String> = url::form_urlencoded::parse(body.as_bytes())
        .into_owned()
        .collect();
    if form.get("client_id").map(String::as_str) != Some(CLIENT_ID)
        || form.get("client_secret").map(String::as_str) != Some(CLIENT_SECRET)
    {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error": "invalid_client"})),
        )
            .into_response();
    }
    match form.get("grant_type").map(String::as_str) {
        Some("authorization_code")
            if form.get("code").map(String::as_str) == Some(CODE)
                && form.contains_key("redirect_uri") =>
        {
            Json(json!({"access_token": access(s.lock().unwrap().generation), "refresh_token": REFRESH, "expires_in": 3599}))
                .into_response()
        }
        Some("refresh_token")
            if form.get("refresh_token").map(String::as_str) == Some(REFRESH)
                && !s.lock().unwrap().revoked =>
        {
            Json(json!({"access_token": access(s.lock().unwrap().generation), "expires_in": 3599}))
                .into_response()
        }
        _ => (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "invalid_grant"})),
        )
            .into_response(),
    }
}

async fn about(State(s): St, h: HeaderMap) -> Response {
    if !authorized(&s, &h) {
        return unauthorized();
    }
    Json(json!({"user": {"emailAddress": EMAIL}})).into_response()
}

async fn list(State(s): St, h: HeaderMap, Query(q): Query<HashMap<String, String>>) -> Response {
    if !authorized(&s, &h) {
        return unauthorized();
    }
    let query = q.get("q").cloned().unwrap_or_default();
    let i = s.lock().unwrap();
    let found: Vec<Value> = i
        .files
        .iter()
        .filter(|f| {
            if query.contains("application/vnd.google-apps.folder") {
                f.folder && query.contains(&format!("name = '{}'", f.name))
            } else {
                !f.folder
                    && f.parent
                        .as_ref()
                        .is_some_and(|p| query.contains(&format!("'{p}' in parents")))
            }
        })
        .map(meta)
        .collect();
    Json(json!({"files": found})).into_response()
}

async fn one(State(s): St, h: HeaderMap, Path(id): Path<String>) -> Response {
    if !authorized(&s, &h) {
        return unauthorized();
    }
    match s.lock().unwrap().files.iter().find(|f| f.id == id) {
        Some(f) => Json(json!({"id": f.id, "trashed": false, "name": f.name})).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn create_folder(State(s): St, h: HeaderMap, Json(b): Json<Value>) -> Response {
    if !authorized(&s, &h) {
        return unauthorized();
    }
    assert_eq!(b["mimeType"], "application/vnd.google-apps.folder");
    let mut i = s.lock().unwrap();
    i.next += 1;
    let id = format!("d{}", i.next);
    let name = b["name"].as_str().unwrap().to_owned();
    i.files.push(FakeFile {
        id: id.clone(),
        name,
        parent: None,
        folder: true,
        bytes: Vec::new(),
        created: OffsetDateTime::now_utc(),
    });
    Json(json!({"id": id})).into_response()
}

async fn remove(State(s): St, h: HeaderMap, Path(id): Path<String>) -> Response {
    if !authorized(&s, &h) {
        return unauthorized();
    }
    let mut i = s.lock().unwrap();
    let before = i.files.len();
    i.files.retain(|f| f.id != id);
    if i.files.len() == before {
        StatusCode::NOT_FOUND.into_response()
    } else {
        StatusCode::NO_CONTENT.into_response()
    }
}

async fn begin(
    State(s): St,
    h: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    Json(b): Json<Value>,
) -> Response {
    if !authorized(&s, &h) {
        return unauthorized();
    }
    assert_eq!(q.get("uploadType").map(String::as_str), Some("resumable"));
    let mut i = s.lock().unwrap();
    if i.down {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    }
    i.next += 1;
    let upload = format!("u{}", i.next);
    let parent = b["parents"][0].as_str().map(str::to_owned);
    i.uploads.insert(
        upload.clone(),
        (b["name"].as_str().unwrap().to_owned(), parent, Vec::new()),
    );
    let location = format!(
        "{}/upload/drive/v3/files?uploadType=resumable&upload_id={upload}",
        i.base
    );
    (StatusCode::OK, [(header::LOCATION, location)]).into_response()
}

fn range_header(len: usize) -> Vec<(header::HeaderName, String)> {
    if len == 0 {
        Vec::new()
    } else {
        vec![(header::RANGE, format!("bytes=0-{}", len - 1))]
    }
}

fn incomplete(len: usize) -> Response {
    let mut r = StatusCode::PERMANENT_REDIRECT.into_response();
    for (k, v) in range_header(len) {
        r.headers_mut().insert(k, v.parse().unwrap());
    }
    r
}

async fn chunk(
    State(s): St,
    Query(q): Query<HashMap<String, String>>,
    h: HeaderMap,
    body: Bytes,
) -> Response {
    let Some(upload) = q.get("upload_id").cloned() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let range = h
        .get(header::CONTENT_RANGE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    if !authorized(&s, &h) {
        return unauthorized();
    }
    let mut i = s.lock().unwrap();
    if i.down {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    }
    let Some(stored) = i.uploads.get(&upload).map(|u| u.2.len()) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    // Status query.
    if range == "bytes */*" {
        return incomplete(stored);
    }
    let spec = range.strip_prefix("bytes ").expect("Content-Range");
    let (span, total) = spec.split_once('/').unwrap();
    let (a, b) = span.split_once('-').unwrap();
    let (a, b): (usize, usize) = (a.parse().unwrap(), b.parse().unwrap());
    assert_eq!(
        b + 1 - a,
        body.len(),
        "Content-Range does not match the body"
    );
    i.data_puts += 1;
    if i.fail_put == Some(i.data_puts) {
        i.fail_put = None;
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    }
    if a != stored {
        return (
            StatusCode::BAD_REQUEST,
            format!("offset {a} attendu {stored}"),
        )
            .into_response();
    }
    let last = total != "*";
    if !last && !body.len().is_multiple_of(QUANTUM) {
        return (StatusCode::BAD_REQUEST, "chunk not a multiple of 256 KiB").into_response();
    }
    i.uploads
        .get_mut(&upload)
        .unwrap()
        .2
        .extend_from_slice(&body);
    if i.expire_after_put == Some(i.data_puts) {
        i.expire_after_put = None;
        i.generation += 1;
    }
    if !last {
        return incomplete(stored + body.len());
    }
    let (name, parent, bytes) = i.uploads.remove(&upload).unwrap();
    assert_eq!(bytes.len(), total.parse::<usize>().unwrap());
    i.next += 1;
    let f = FakeFile {
        id: format!("f{}", i.next),
        name,
        parent,
        folder: false,
        bytes,
        created: OffsetDateTime::now_utc(),
    };
    let m = meta(&f);
    i.files.push(f);
    Json(m).into_response()
}
