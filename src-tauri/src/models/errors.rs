use std::fmt;

/// Application error type: structured, context-aware error handling
#[derive(Debug, Clone)]
pub enum AppError {
    /// User input validation failed → 400
    ValidationFailed(String),

    /// Authentication failed → 401
    Unauthorized(String),

    /// Spotify API error
    SpotifyApi { status: u16, message: String },

    /// Shikimori API error
    ShikimoriApi { status: u16, message: String },

    /// Database error (expose generic message to user)
    DatabaseError(String),

    /// External service temporarily unavailable → 503
    ServiceUnavailable(String),

    /// Audio playback error
    PlayerError(String),

    /// OAuth/Token error
    TokenError(String),
}

impl AppError {
    /// User-safe message (never exposes internal system details)
    /// This is what gets sent to the frontend
    pub fn user_message(&self) -> String {
        match self {
            AppError::ValidationFailed(msg) => format!("Invalid input: {}", msg),

            AppError::Unauthorized(_) => {
                "Authentication failed. Please re-authenticate.".into()
            }

            AppError::SpotifyApi { status, .. } => {
                format!("Spotify API error ({}). Try again later.", status)
            }

            AppError::ShikimoriApi { status, .. } => {
                format!("Shikimori API error ({}). Try again later.", status)
            }

            AppError::DatabaseError(_) => "System error. Please try again.".into(),

            AppError::ServiceUnavailable(_) => {
                "Service temporarily unavailable. Please try again later.".into()
            }

            AppError::PlayerError(msg) => {
                format!("Playback error: {}", msg)
            }

            AppError::TokenError(_) => "Token error. Please re-authenticate.".into(),
        }
    }

    /// Internal message (logged server-side, never sent to frontend)
    /// This contains actual error details for debugging
    pub fn internal_message(&self) -> String {
        match self {
            AppError::ValidationFailed(msg) => msg.clone(),
            AppError::Unauthorized(msg) => msg.clone(),
            AppError::SpotifyApi { status, message } => {
                format!("Spotify API returned {}: {}", status, message)
            }
            AppError::ShikimoriApi { status, message } => {
                format!("Shikimori API returned {}: {}", status, message)
            }
            AppError::DatabaseError(msg) => format!("Database error: {}", msg),
            AppError::ServiceUnavailable(msg) => msg.clone(),
            AppError::PlayerError(msg) => msg.clone(),
            AppError::TokenError(msg) => msg.clone(),
        }
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.user_message())
    }
}

impl std::error::Error for AppError {}

// ============================================================================
// Conversions from common error types
// ============================================================================

impl From<crate::models::validators::ValidationError> for AppError {
    fn from(err: crate::models::validators::ValidationError) -> Self {
        AppError::ValidationFailed(err.reason)
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        // Log internally, don't expose DB details to user
        tracing::error!("Database error: {}", err);
        AppError::DatabaseError("Database operation failed".into())
    }
}

impl From<reqwest::Error> for AppError {
    fn from(err: reqwest::Error) -> Self {
        let status = err.status().map(|s| s.as_u16()).unwrap_or(0);

        if err.status().map(|s| s.is_server_error()).unwrap_or(false) {
            AppError::ServiceUnavailable(err.to_string())
        } else {
            AppError::SpotifyApi {
                status,
                message: err.to_string(),
            }
        }
    }
}

impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        tracing::error!("JSON deserialization error: {}", err);
        AppError::ValidationFailed("Invalid response format".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_messages_are_generic() {
        let db_err = AppError::DatabaseError("Password is wrong".into());
        // User should NOT see the specifics
        assert!(!db_err.user_message().contains("Password"));
    }

    #[test]
    fn test_internal_messages_contain_details() {
        let db_err = AppError::DatabaseError("Password is wrong".into());
        // Internally, we keep the detail for logging
        assert!(db_err.internal_message().contains("Password"));
    }
}
