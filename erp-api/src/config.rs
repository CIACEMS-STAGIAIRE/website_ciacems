use std::{env, net::SocketAddr, time::Duration};

use anyhow::{Context, Result, bail};

/// How emails leave the API.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MailTransport {
    /// Real SMTP server (Hostinger today, Stalwart later).
    Smtp,
    /// Development: the message is written to the logs, never sent.
    Log,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SmtpTls {
    /// TLS from the first byte (port 465).
    Implicit,
    /// Plain connection upgraded with STARTTLS (port 587).
    StartTls,
}

#[derive(Clone, Debug)]
pub struct SmtpConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub tls: SmtpTls,
}

/// Limits that protect authentication. Defaults follow the CIACEMS policy:
/// 3 attempts per minute per account, IP and account blocking, progressive lockout.
#[derive(Clone, Debug)]
pub struct AuthLimits {
    /// Login attempts allowed per account (email) per minute, failed or not.
    pub login_per_account_per_minute: i64,
    /// Failed logins allowed per IP per minute. Successful logins are not counted, so
    /// colleagues sharing the office's public IP are not blocked by each other.
    pub login_failures_per_ip_per_minute: i64,
    /// Failed logins allowed per IP per hour.
    pub login_failures_per_ip_per_hour: i64,
    /// Consecutive failures before the account is locked.
    pub lockout_threshold: i32,
    /// First lockout duration; it doubles at each new lockout, up to `lockout_max`.
    pub lockout_base: Duration,
    pub lockout_max: Duration,
    /// Wrong one-time codes allowed for one login challenge.
    pub otp_max_attempts: i32,
    pub otp_ttl: Duration,
    pub otp_resend_cooldown: Duration,
    pub otp_max_resends: i32,
    pub otp_verify_per_ip_per_minute: i64,
    pub forgot_per_ip_per_15min: i64,
    pub forgot_per_account_per_hour: i64,
    pub reset_per_ip_per_15min: i64,
    pub change_password_per_user_per_15min: i64,
    /// Requests allowed per IP per minute on the whole API (in memory, per instance).
    pub api_per_ip_per_minute: u32,
}

impl Default for AuthLimits {
    fn default() -> Self {
        Self {
            login_per_account_per_minute: 3,
            login_failures_per_ip_per_minute: 3,
            login_failures_per_ip_per_hour: 30,
            lockout_threshold: 5,
            lockout_base: Duration::from_secs(15 * 60),
            lockout_max: Duration::from_secs(24 * 3600),
            otp_max_attempts: 5,
            otp_ttl: Duration::from_secs(10 * 60),
            otp_resend_cooldown: Duration::from_secs(60),
            otp_max_resends: 3,
            otp_verify_per_ip_per_minute: 10,
            forgot_per_ip_per_15min: 5,
            forgot_per_account_per_hour: 3,
            reset_per_ip_per_15min: 10,
            change_password_per_user_per_15min: 5,
            api_per_ip_per_minute: 300,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub bind_addr: SocketAddr,
    /// Public address of the ERP frontend, e.g. https://erp.ciacems.net.
    /// Used for links in emails and to check the Origin of every write request.
    pub app_origin: String,
    /// `true` in production: cookies are `Secure` and use the `__Host-` prefix.
    pub cookie_secure: bool,
    /// Number of reverse proxies in front of the API (Traefik under Dokploy = 1).
    /// 0 means the TCP peer address is the client.
    pub trusted_proxy_hops: usize,
    /// Optional secret mixed into every password hash (Argon2 "secret").
    pub password_pepper: Option<String>,
    pub mail_transport: MailTransport,
    pub mail_from: String,
    pub smtp: Option<SmtpConfig>,
    pub session_idle: Duration,
    pub session_absolute: Duration,
    pub invite_ttl: Duration,
    pub reset_ttl: Duration,
    pub limits: AuthLimits,
    /// Public IPs of the office. When set, attendance can only be recorded from them.
    pub office_ips: Vec<std::net::IpAddr>,
    /// Office location (OFFICE_LAT / OFFICE_LON). When set, a check-in away from the office
    /// network must come with a position within the radius.
    pub office_geo: Option<crate::geo::OfficeGeo>,
    /// Go-live date of the leave module (LEAVE_START_DATE, YYYY-MM-DD): paid leave is earned
    /// from the later of this date and the start date. Unset: nothing is earned.
    pub leave_start_date: Option<time::Date>,
    /// Tests only: the date used as "today" (Abidjan). Always None outside tests.
    pub today_override: Option<time::Date>,
    /// Tests only: lets the server fetch from loopback / private addresses (logos of the shortcuts).
    /// Always false in production, where such addresses are refused (no access to the internal network).
    pub allow_private_fetch: bool,
    /// Start of the working day (Abidjan time, HH:MM). Later arrivals count as late.
    pub workday_start: String,
    /// Folder where uploaded documents are stored (a persistent volume in production).
    pub documents_dir: std::path::PathBuf,
    /// Largest accepted document, in bytes.
    pub document_max_bytes: usize,
    /// Server secret mixed into every vault key derivation (VAULT_KEY, 32 random bytes in
    /// base64). Without it the vault is unavailable. Never change it: existing vaults
    /// could no longer be opened.
    pub vault_key: Option<Vec<u8>>,
    /// Memory cost of the vault passphrase derivation, in MiB.
    pub vault_kdf_mib: u32,
    /// An open vault locks itself after this much inactivity.
    pub vault_idle: Duration,
    /// Google OAuth client for the Drive backups (GOOGLE_CLIENT_ID / GOOGLE_CLIENT_SECRET).
    pub google_client_id: Option<String>,
    pub google_client_secret: Option<String>,
    /// Public age key the backups are encrypted to (BACKUP_AGE_RECIPIENT, "age1…").
    pub backup_age_recipient: Option<String>,
    /// Google endpoints; only tests point them elsewhere.
    pub google_auth_url: String,
    pub google_token_url: String,
    pub google_api_base: String,
    /// Upload chunk size (a multiple of 256 KiB) and the first retry delay.
    pub backup_chunk_bytes: usize,
    pub backup_retry_ms: u64,
}

const GOOGLE_AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const GOOGLE_API_BASE: &str = "https://www.googleapis.com";
const BACKUP_CHUNK_BYTES: usize = 8 * 1024 * 1024;

fn var(name: &str) -> Option<String> {
    env::var(name).ok().map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
}

fn parse_or<T: std::str::FromStr>(name: &str, default: T) -> Result<T> {
    match var(name) {
        Some(v) => v.parse().map_err(|_| anyhow::anyhow!("{name} is not valid")),
        None => Ok(default),
    }
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let database_url = var("DATABASE_URL").context("DATABASE_URL is required")?;
        let app_origin = var("APP_ORIGIN").context("APP_ORIGIN is required (e.g. https://erp.ciacems.net)")?;
        let app_origin = app_origin.trim_end_matches('/').to_owned();
        let cookie_secure: bool = parse_or("COOKIE_SECURE", true)?;
        if cookie_secure && !app_origin.starts_with("https://") {
            bail!("APP_ORIGIN must use https:// when COOKIE_SECURE=true");
        }
        let mail_transport = match var("MAIL_TRANSPORT").as_deref().unwrap_or("smtp") {
            "smtp" => MailTransport::Smtp,
            "log" => MailTransport::Log,
            other => bail!("MAIL_TRANSPORT must be smtp or log, not {other}"),
        };
        let smtp = if mail_transport == MailTransport::Smtp {
            let tls = match var("SMTP_TLS").as_deref().unwrap_or("implicit") {
                "implicit" => SmtpTls::Implicit,
                "starttls" => SmtpTls::StartTls,
                other => bail!("SMTP_TLS must be implicit or starttls, not {other}"),
            };
            Some(SmtpConfig {
                host: var("SMTP_HOST").context("SMTP_HOST is required with MAIL_TRANSPORT=smtp")?,
                port: parse_or("SMTP_PORT", if tls == SmtpTls::Implicit { 465 } else { 587 })?,
                username: var("SMTP_USERNAME").context("SMTP_USERNAME is required")?,
                password: var("SMTP_PASSWORD").context("SMTP_PASSWORD is required")?,
                tls,
            })
        } else {
            None
        };
        Ok(Self {
            database_url,
            bind_addr: parse_or("BIND_ADDR", "0.0.0.0:8080".parse().expect("valid address"))?,
            app_origin,
            cookie_secure,
            trusted_proxy_hops: parse_or("TRUSTED_PROXY_HOPS", 0)?,
            password_pepper: var("PASSWORD_PEPPER"),
            mail_transport,
            mail_from: var("MAIL_FROM").context("MAIL_FROM is required (e.g. CIACEMS ERP <erp@ciacems.net>)")?,
            smtp,
            session_idle: Duration::from_secs(60 * parse_or::<u64>("SESSION_IDLE_MINUTES", 120)?),
            session_absolute: Duration::from_secs(3600 * parse_or::<u64>("SESSION_ABSOLUTE_HOURS", 12)?),
            invite_ttl: Duration::from_secs(3600 * parse_or::<u64>("INVITE_TTL_HOURS", 72)?),
            reset_ttl: Duration::from_secs(60 * parse_or::<u64>("RESET_TTL_MINUTES", 30)?),
            limits: AuthLimits::default(),
            office_ips: match var("OFFICE_IPS") {
                Some(v) => v
                    .split(',')
                    .map(|s| s.trim().parse().map_err(|_| anyhow::anyhow!("OFFICE_IPS: {s} is not an IP address")))
                    .collect::<Result<_>>()?,
                None => Vec::new(),
            },
            office_geo: match (var("OFFICE_LAT"), var("OFFICE_LON")) {
                (Some(lat), Some(lon)) => {
                    let lat: f64 = lat.parse().map_err(|_| anyhow::anyhow!("OFFICE_LAT is not valid"))?;
                    let lon: f64 = lon.parse().map_err(|_| anyhow::anyhow!("OFFICE_LON is not valid"))?;
                    if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
                        bail!("OFFICE_LAT / OFFICE_LON are out of range");
                    }
                    let radius_m: f64 = parse_or("OFFICE_RADIUS_M", 50.0)?;
                    let max_accuracy_m: f64 = parse_or("GEO_MAX_ACCURACY_M", 100.0)?;
                    if !(radius_m > 0.0 && max_accuracy_m > 0.0) {
                        bail!("OFFICE_RADIUS_M and GEO_MAX_ACCURACY_M must be positive");
                    }
                    Some(crate::geo::OfficeGeo { lat, lon, radius_m, max_accuracy_m })
                }
                (None, None) => None,
                _ => bail!("OFFICE_LAT and OFFICE_LON go together"),
            },
            leave_start_date: match var("LEAVE_START_DATE") {
                Some(v) => Some(
                    time::Date::parse(&v, time::macros::format_description!("[year]-[month]-[day]"))
                        .map_err(|_| anyhow::anyhow!("LEAVE_START_DATE must look like 2027-01-01"))?,
                ),
                None => None,
            },
            today_override: None,
            allow_private_fetch: false,
            workday_start: {
                let v = var("WORKDAY_START").unwrap_or_else(|| "08:30".into());
                let ok = v.len() == 5 && v.as_bytes()[2] == b':' && v[..2].parse::<u8>().is_ok_and(|h| h < 24) && v[3..].parse::<u8>().is_ok_and(|m| m < 60);
                if !ok {
                    bail!("WORKDAY_START must look like 08:30");
                }
                v
            },
            documents_dir: var("DOCUMENTS_DIR").unwrap_or_else(|| "./data/documents".into()).into(),
            document_max_bytes: {
                let mb: usize = parse_or("DOCUMENT_MAX_MB", 25)?;
                if !(1..=100).contains(&mb) {
                    bail!("DOCUMENT_MAX_MB must be between 1 and 100");
                }
                mb * 1024 * 1024
            },
            vault_key: match var("VAULT_KEY") {
                Some(v) => {
                    use base64::Engine;
                    let key = base64::engine::general_purpose::STANDARD
                        .decode(v)
                        .map_err(|_| anyhow::anyhow!("VAULT_KEY must be base64 (openssl rand -base64 32)"))?;
                    if !(32..=64).contains(&key.len()) {
                        bail!("VAULT_KEY must hold 32 to 64 random bytes (openssl rand -base64 32)");
                    }
                    Some(key)
                }
                None => None,
            },
            vault_kdf_mib: {
                let mib: u32 = parse_or("VAULT_KDF_MIB", 64)?;
                if !(19..=1024).contains(&mib) {
                    bail!("VAULT_KDF_MIB must be between 19 and 1024");
                }
                mib
            },
            vault_idle: {
                let min: u64 = parse_or("VAULT_IDLE_MINUTES", 5)?;
                if !(1..=60).contains(&min) {
                    bail!("VAULT_IDLE_MINUTES must be between 1 and 60");
                }
                Duration::from_secs(60 * min)
            },
            google_client_id: var("GOOGLE_CLIENT_ID"),
            google_client_secret: var("GOOGLE_CLIENT_SECRET"),
            backup_age_recipient: var("BACKUP_AGE_RECIPIENT"),
            google_auth_url: GOOGLE_AUTH_URL.into(),
            google_token_url: GOOGLE_TOKEN_URL.into(),
            google_api_base: GOOGLE_API_BASE.into(),
            backup_chunk_bytes: BACKUP_CHUNK_BYTES,
            backup_retry_ms: 1000,
        })
    }

    /// Configuration for tests: log mailer, insecure cookies, default limits.
    pub fn for_tests(database_url: String) -> Self {
        Self {
            database_url,
            bind_addr: "127.0.0.1:0".parse().expect("valid address"),
            app_origin: "http://localhost:5174".into(),
            cookie_secure: false,
            trusted_proxy_hops: 0,
            password_pepper: Some("test-pepper".into()),
            mail_transport: MailTransport::Log,
            mail_from: "CIACEMS ERP <erp@example.test>".into(),
            smtp: None,
            session_idle: Duration::from_secs(7200),
            session_absolute: Duration::from_secs(12 * 3600),
            invite_ttl: Duration::from_secs(72 * 3600),
            reset_ttl: Duration::from_secs(30 * 60),
            limits: AuthLimits::default(),
            office_ips: Vec::new(),
            office_geo: None,
            leave_start_date: None,
            today_override: None,
            allow_private_fetch: false,
            workday_start: "08:30".into(),
            documents_dir: std::env::temp_dir().join(format!("erp-docs-{}", uuid::Uuid::new_v4())),
            document_max_bytes: 1024 * 1024,
            vault_key: Some(b"test-vault-key-0123456789abcdef!!".to_vec()),
            vault_kdf_mib: 1,
            vault_idle: Duration::from_secs(300),
            google_client_id: None,
            google_client_secret: None,
            backup_age_recipient: None,
            google_auth_url: GOOGLE_AUTH_URL.into(),
            google_token_url: GOOGLE_TOKEN_URL.into(),
            google_api_base: GOOGLE_API_BASE.into(),
            backup_chunk_bytes: BACKUP_CHUNK_BYTES,
            backup_retry_ms: 1000,
        }
    }

    pub fn session_cookie_name(&self) -> &'static str {
        if self.cookie_secure { "__Host-erp_session" } else { "erp_session" }
    }

    pub fn challenge_cookie_name(&self) -> &'static str {
        if self.cookie_secure { "__Host-erp_login" } else { "erp_login" }
    }
}
