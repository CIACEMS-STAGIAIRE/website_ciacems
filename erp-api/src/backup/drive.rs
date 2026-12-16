//! Google Drive, the little the backups need: OAuth tokens, one folder, resumable
//! uploads, listing and deleting. Only the `drive.file` scope: the ERP sees the files
//! it created, nothing else of the office Drive.

use std::time::Duration;

use anyhow::{Context, anyhow, bail};
use reqwest::{Client, Method, Response, StatusCode, header};
use serde_json::{Value, json};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use tokio::sync::mpsc;

use crate::config::Config;

pub const FOLDER_NAME: &str = "Sauvegardes ERP";
const FOLDER_MIME: &str = "application/vnd.google-apps.folder";
const RETRIES: u32 = 3;

#[derive(Debug, thiserror::Error)]
pub enum DriveError {
    /// Google refused the refresh token: access was revoked or expired.
    #[error("Accès au Drive refusé : reconnectez Google Drive.")]
    Revoked,
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

#[derive(Clone, Debug)]
pub struct DriveFile {
    pub id: String,
    pub name: String,
    pub size: u64,
    pub created: OffsetDateTime,
}

pub struct Drive {
    http: Client,
    api: String,
    token_url: String,
    client_id: String,
    client_secret: String,
}

async fn json_of(resp: Response) -> anyhow::Result<Value> {
    let bytes = resp.bytes().await.context("réponse de Google illisible")?;
    serde_json::from_slice(&bytes).context("réponse de Google illisible")
}

/// "HTTP 503" style message: never the body, which could echo a request.
fn failed(what: &str, status: StatusCode) -> anyhow::Error {
    anyhow!("{what} : Google a répondu {}", status.as_u16())
}

impl Drive {
    pub fn new(config: &Config) -> Option<Drive> {
        let http = Client::builder()
            .connect_timeout(Duration::from_secs(20))
            .timeout(Duration::from_secs(600))
            .build()
            .ok()?;
        Some(Drive {
            http,
            api: config.google_api_base.trim_end_matches('/').to_owned(),
            token_url: config.google_token_url.clone(),
            client_id: config.google_client_id.clone()?,
            client_secret: config.google_client_secret.clone()?,
        })
    }

    async fn token(&self, fields: &[(&str, &str)]) -> anyhow::Result<(StatusCode, Value)> {
        let body = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("client_id", &self.client_id)
            .append_pair("client_secret", &self.client_secret)
            .extend_pairs(fields)
            .finish();
        let resp = self
            .http
            .post(&self.token_url)
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(body)
            .send()
            .await
            .context("Google injoignable")?;
        let status = resp.status();
        Ok((status, json_of(resp).await.unwrap_or(Value::Null)))
    }

    /// Trades the one-time code from the consent screen for a refresh token.
    pub async fn exchange_code(&self, code: &str, redirect_uri: &str) -> anyhow::Result<String> {
        let (status, v) = self
            .token(&[
                ("grant_type", "authorization_code"),
                ("code", code),
                ("redirect_uri", redirect_uri),
            ])
            .await?;
        if !status.is_success() {
            return Err(failed("Connexion à Google refusée", status));
        }
        v["refresh_token"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| {
                anyhow!("Google n'a pas fourni d'accès durable : recommencez la connexion.")
            })
    }

    pub async fn access_token(&self, refresh: &str) -> Result<String, DriveError> {
        let (status, v) = self
            .token(&[("grant_type", "refresh_token"), ("refresh_token", refresh)])
            .await?;
        if status.is_success() {
            return v["access_token"]
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| DriveError::Other(anyhow!("jeton d'accès absent")));
        }
        if v["error"] == "invalid_grant" {
            return Err(DriveError::Revoked);
        }
        Err(DriveError::Other(failed("Jeton d'accès refusé", status)))
    }

    fn url(&self, path: &str, query: &[(&str, &str)]) -> anyhow::Result<url::Url> {
        let mut u = url::Url::parse(&format!("{}{path}", self.api))
            .context("adresse de l'API Google invalide")?;
        if !query.is_empty() {
            u.query_pairs_mut().extend_pairs(query);
        }
        Ok(u)
    }

    async fn call(
        &self,
        method: Method,
        url: url::Url,
        access: &str,
        body: Option<Value>,
    ) -> anyhow::Result<Response> {
        let mut req = self.http.request(method, url).bearer_auth(access);
        if let Some(b) = body {
            req = req
                .header(header::CONTENT_TYPE, "application/json; charset=UTF-8")
                .body(b.to_string());
        }
        req.send().await.context("Google Drive injoignable")
    }

    pub async fn account_email(&self, access: &str) -> anyhow::Result<String> {
        let resp = self
            .call(
                Method::GET,
                self.url("/drive/v3/about", &[("fields", "user(emailAddress)")])?,
                access,
                None,
            )
            .await?;
        if !resp.status().is_success() {
            return Err(failed("Lecture du compte Google", resp.status()));
        }
        let v = json_of(resp).await?;
        v["user"]["emailAddress"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| anyhow!("adresse du compte Google absente"))
    }

    /// The backup folder: `known` if it still exists, else found by name, else created.
    pub async fn ensure_folder(&self, access: &str, known: Option<&str>) -> anyhow::Result<String> {
        if let Some(id) = known {
            let resp = self
                .call(
                    Method::GET,
                    self.url(
                        &format!("/drive/v3/files/{id}"),
                        &[("fields", "id,trashed")],
                    )?,
                    access,
                    None,
                )
                .await?;
            if resp.status().is_success() {
                let v = json_of(resp).await?;
                if v["trashed"] != true {
                    return Ok(id.to_owned());
                }
            } else if resp.status() != StatusCode::NOT_FOUND {
                return Err(failed("Lecture du dossier de sauvegarde", resp.status()));
            }
        }
        let q =
            format!("name = '{FOLDER_NAME}' and mimeType = '{FOLDER_MIME}' and trashed = false");
        let resp = self
            .call(
                Method::GET,
                self.url(
                    "/drive/v3/files",
                    &[("q", &q), ("fields", "files(id)"), ("spaces", "drive")],
                )?,
                access,
                None,
            )
            .await?;
        if !resp.status().is_success() {
            return Err(failed("Recherche du dossier de sauvegarde", resp.status()));
        }
        if let Some(id) = json_of(resp).await?["files"][0]["id"].as_str() {
            return Ok(id.to_owned());
        }
        let resp = self
            .call(
                Method::POST,
                self.url("/drive/v3/files", &[("fields", "id")])?,
                access,
                Some(json!({"name": FOLDER_NAME, "mimeType": FOLDER_MIME})),
            )
            .await?;
        if !resp.status().is_success() {
            return Err(failed("Création du dossier de sauvegarde", resp.status()));
        }
        json_of(resp).await?["id"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| anyhow!("identifiant du dossier absent"))
    }

    /// Resumable upload of the chunks as they come. Every chunk but the last is a
    /// multiple of 256 KiB; the total is only known with the last one. An empty
    /// chunk marks the end: if the stream stops without it, the upload is left
    /// unfinished, so no partial file appears. An access token that expires on
    /// the way (they last an hour) is renewed from `refresh` into `access`.
    pub async fn upload(
        &self,
        refresh: &str,
        access: &mut String,
        folder: &str,
        name: &str,
        mut chunks: mpsc::Receiver<Vec<u8>>,
        retry_ms: u64,
    ) -> anyhow::Result<DriveFile> {
        let resp = self
            .http
            .post(self.url(
                "/upload/drive/v3/files",
                &[
                    ("uploadType", "resumable"),
                    ("fields", "id,name,size,createdTime"),
                ],
            )?)
            .bearer_auth(&*access)
            .header(header::CONTENT_TYPE, "application/json; charset=UTF-8")
            .header("X-Upload-Content-Type", "application/octet-stream")
            .body(json!({"name": name, "parents": [folder]}).to_string())
            .send()
            .await
            .context("Google Drive injoignable")?;
        if !resp.status().is_success() {
            return Err(failed("Début de l'envoi", resp.status()));
        }
        let session = resp
            .headers()
            .get(header::LOCATION)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned)
            .ok_or_else(|| anyhow!("Google n'a pas ouvert de session d'envoi"))?;
        let interrupted = || anyhow!("archive interrompue avant la fin");
        let mut current = chunks.recv().await.ok_or_else(interrupted)?;
        if current.is_empty() {
            bail!("archive vide");
        }
        let mut offset = 0u64;
        loop {
            let next = chunks.recv().await.ok_or_else(interrupted)?;
            let last = next.is_empty();
            let done = self
                .send_chunk(&session, refresh, access, offset, &current, last, retry_ms)
                .await?;
            offset += current.len() as u64;
            if last {
                let v = done.ok_or_else(|| anyhow!("Google n'a pas confirmé la fin de l'envoi"))?;
                let file = parse_file(&v)?;
                if file.size != offset {
                    bail!(
                        "taille sur le Drive ({}) différente de l'archive ({offset})",
                        file.size
                    );
                }
                return Ok(file);
            }
            current = next;
        }
    }

    /// One chunk, retried after asking Google how much it already holds.
    /// Returns the file's metadata once the last chunk is accepted.
    #[allow(clippy::too_many_arguments)]
    async fn send_chunk(
        &self,
        session: &str,
        refresh: &str,
        access: &mut String,
        offset: u64,
        data: &[u8],
        last: bool,
        retry_ms: u64,
    ) -> anyhow::Result<Option<Value>> {
        let end = offset + data.len() as u64;
        let total = if last {
            end.to_string()
        } else {
            "*".to_owned()
        };
        let mut from = 0usize;
        let mut attempt = 0u32;
        let mut renewed = false;
        loop {
            let range = format!("bytes {}-{}/{total}", offset + from as u64, end - 1);
            let sent = self
                .http
                .put(session)
                .bearer_auth(&*access)
                .header(header::CONTENT_RANGE, range)
                .body(data[from..].to_vec())
                .send()
                .await;
            let retry = match sent {
                Ok(resp) if resp.status() == StatusCode::PERMANENT_REDIRECT => {
                    let held = held(&resp);
                    if held >= end {
                        return Ok(None);
                    }
                    // Part of the chunk was kept: send the rest.
                    from = usize::try_from(held.saturating_sub(offset)).unwrap_or(0);
                    true
                }
                Ok(resp) if resp.status().is_success() => return Ok(Some(json_of(resp).await?)),
                Ok(resp) if resp.status() == StatusCode::UNAUTHORIZED && !renewed => {
                    // The hour is up: a new access token, the same chunk again.
                    renewed = true;
                    *access = self
                        .access_token(refresh)
                        .await
                        .map_err(anyhow::Error::from)?;
                    continue;
                }
                Ok(resp)
                    if !(resp.status().is_server_error()
                        || resp.status() == StatusCode::TOO_MANY_REQUESTS
                        || resp.status() == StatusCode::REQUEST_TIMEOUT) =>
                {
                    return Err(failed("Envoi refusé", resp.status()));
                }
                _ => {
                    // Network error or Google busy: how much did it keep?
                    if attempt < RETRIES {
                        tokio::time::sleep(Duration::from_millis(retry_ms << attempt)).await;
                        if let Ok(resp) = self
                            .http
                            .put(session)
                            .bearer_auth(&*access)
                            .header(header::CONTENT_RANGE, "bytes */*")
                            .send()
                            .await
                        {
                            if resp.status().is_success() {
                                return Ok(Some(json_of(resp).await?));
                            }
                            if resp.status() == StatusCode::PERMANENT_REDIRECT {
                                let held = held(&resp);
                                if held < offset {
                                    bail!("Google a perdu une partie de l'envoi");
                                }
                                if held >= end && !last {
                                    return Ok(None);
                                }
                                from = usize::try_from(held - offset).unwrap_or(0);
                            }
                        }
                    }
                    true
                }
            };
            if retry {
                attempt += 1;
                if attempt > RETRIES {
                    bail!("envoi interrompu après {RETRIES} nouvelles tentatives");
                }
            }
        }
    }

    pub async fn list(&self, access: &str, folder: &str) -> anyhow::Result<Vec<DriveFile>> {
        let q = format!("'{folder}' in parents and trashed = false");
        let resp = self
            .call(
                Method::GET,
                self.url(
                    "/drive/v3/files",
                    &[
                        ("q", &q),
                        ("fields", "files(id,name,size,createdTime)"),
                        ("pageSize", "1000"),
                    ],
                )?,
                access,
                None,
            )
            .await?;
        if !resp.status().is_success() {
            return Err(failed("Liste des sauvegardes", resp.status()));
        }
        let v = json_of(resp).await?;
        v["files"]
            .as_array()
            .map(|a| a.iter().map(parse_file).collect())
            .unwrap_or_else(|| Ok(Vec::new()))
    }

    pub async fn delete(&self, access: &str, id: &str) -> anyhow::Result<()> {
        let resp = self
            .call(
                Method::DELETE,
                self.url(&format!("/drive/v3/files/{id}"), &[])?,
                access,
                None,
            )
            .await?;
        if resp.status().is_success() || resp.status() == StatusCode::NOT_FOUND {
            Ok(())
        } else {
            Err(failed(
                "Suppression d'une ancienne sauvegarde",
                resp.status(),
            ))
        }
    }
}

/// Bytes Google holds, from `Range: bytes=0-N` (none yet: 0).
fn held(resp: &Response) -> u64 {
    resp.headers()
        .get(header::RANGE)
        .and_then(|v| v.to_str().ok())
        .and_then(|r| r.rsplit('-').next())
        .and_then(|n| n.parse::<u64>().ok())
        .map_or(0, |n| n + 1)
}

fn parse_file(v: &Value) -> anyhow::Result<DriveFile> {
    Ok(DriveFile {
        id: v["id"]
            .as_str()
            .context("identifiant de fichier absent")?
            .to_owned(),
        name: v["name"].as_str().unwrap_or_default().to_owned(),
        size: v["size"]
            .as_str()
            .and_then(|s| s.parse().ok())
            .or_else(|| v["size"].as_u64())
            .unwrap_or(0),
        created: v["createdTime"]
            .as_str()
            .and_then(|t| OffsetDateTime::parse(t, &Rfc3339).ok())
            .unwrap_or(OffsetDateTime::UNIX_EPOCH),
    })
}
