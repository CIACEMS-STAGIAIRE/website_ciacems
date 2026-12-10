use axum::{
    Json,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde_json::json;

/// Errors returned to the browser. Messages are in French and never reveal whether
/// an account exists.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    BadRequest(String),
    #[error("Email ou mot de passe incorrect.")]
    InvalidCredentials,
    #[error("Non connecté.")]
    Unauthorized,
    #[error("Votre demande de connexion a expiré. Recommencez.")]
    LoginExpired,
    #[error("Accès refusé.")]
    Forbidden,
    #[error("Introuvable.")]
    NotFound,
    #[error("{0}")]
    Conflict(String),
    /// The vault must be opened first (passphrase or PIN).
    #[error("Le coffre-fort est verrouillé.")]
    VaultLocked,
    #[error("{0}")]
    Unavailable(String),
    #[error("Trop de tentatives. Réessayez dans {} minute(s).", retry_after_secs.div_ceil(60).max(1))]
    TooManyRequests { retry_after_secs: u64 },
    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        AppError::Internal(e.into())
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = match &self {
            AppError::BadRequest(_) => StatusCode::UNPROCESSABLE_ENTITY,
            AppError::InvalidCredentials | AppError::Unauthorized | AppError::LoginExpired => StatusCode::UNAUTHORIZED,
            AppError::Forbidden => StatusCode::FORBIDDEN,
            AppError::NotFound => StatusCode::NOT_FOUND,
            AppError::Conflict(_) => StatusCode::CONFLICT,
            AppError::VaultLocked => StatusCode::LOCKED,
            AppError::Unavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
            AppError::TooManyRequests { .. } => StatusCode::TOO_MANY_REQUESTS,
            AppError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        let message = match &self {
            AppError::Internal(e) => {
                tracing::error!(error = ?e, "internal error");
                "Erreur interne. Réessayez plus tard.".to_owned()
            }
            other => other.to_string(),
        };
        let mut response = (status, Json(json!({ "error": message }))).into_response();
        if let AppError::TooManyRequests { retry_after_secs } = self
            && let Ok(v) = HeaderValue::from_str(&retry_after_secs.to_string()) {
                response.headers_mut().insert(header::RETRY_AFTER, v);
            }
        response
    }
}

pub type AppResult<T> = Result<T, AppError>;
