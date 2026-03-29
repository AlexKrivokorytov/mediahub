use lazy_static::lazy_static;
use regex::Regex;
use std::fmt;

/// Standard validation error type
#[derive(Debug, Clone)]
pub struct ValidationError {
    pub field: String,
    pub reason: String,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}: {}", self.field, self.reason)
    }
}

impl std::error::Error for ValidationError {}

/// Result type for validation operations
pub type ValidateResult<T> = Result<T, ValidationError>;

/// Trait for structs that need validation
pub trait ValidateInput {
    fn validate(&self) -> ValidateResult<()>;
}

lazy_static! {
    /// OAuth code: 127 chars, alphanumeric + dash/underscore/dot/tilde/plus/slash
    static ref OAUTH_CODE_RE: Regex = Regex::new(r"^[a-zA-Z0-9\-._~+/A-Za-z0-9]+=*$").unwrap();

    /// Discord channel ID: 17-20 digit snowflake
    static ref DISCORD_CHANNEL_RE: Regex = Regex::new(r"^\d{17,20}$").unwrap();

    /// Shikimori API token: Bearer token format
    static ref BEARER_TOKEN_RE: Regex = Regex::new(r"^[a-zA-Z0-9_\-\.]+$").unwrap();

    /// URL validator (basic)
    static ref URL_RE: Regex = Regex::new(r"^https?://").unwrap();
}

// ============================================================================
// Validators for each OAuth service
// ============================================================================

/// Spotify authentication request validator
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct SpotifyAuthCodeRequest {
    pub code: String,
}

impl ValidateInput for SpotifyAuthCodeRequest {
    fn validate(&self) -> ValidateResult<()> {
        if self.code.is_empty() {
            return Err(ValidationError {
                field: "code".into(),
                reason: "OAuth code cannot be empty".into(),
            });
        }

        if self.code.len() > 500 {
            return Err(ValidationError {
                field: "code".into(),
                reason: "OAuth code too long (max 500 chars)".into(),
            });
        }

        if !OAUTH_CODE_RE.is_match(&self.code) {
            return Err(ValidationError {
                field: "code".into(),
                reason: "Invalid OAuth code format".into(),
            });
        }

        Ok(())
    }
}

/// Shikimori authentication request validator
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct ShikimoriAuthTokenRequest {
    pub access_token: String,
}

impl ValidateInput for ShikimoriAuthTokenRequest {
    fn validate(&self) -> ValidateResult<()> {
        if self.access_token.is_empty() {
            return Err(ValidationError {
                field: "access_token".into(),
                reason: "Access token cannot be empty".into(),
            });
        }

        if self.access_token.len() > 500 {
            return Err(ValidationError {
                field: "access_token".into(),
                reason: "Access token too long (max 500 chars)".into(),
            });
        }

        if !BEARER_TOKEN_RE.is_match(&self.access_token) {
            return Err(ValidationError {
                field: "access_token".into(),
                reason: "Invalid token format".into(),
            });
        }

        Ok(())
    }
}

/// Track URL validator for player
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct TrackUrlRequest {
    pub url: String,
}

impl ValidateInput for TrackUrlRequest {
    fn validate(&self) -> ValidateResult<()> {
        if self.url.is_empty() {
            return Err(ValidationError {
                field: "url".into(),
                reason: "Track URL cannot be empty".into(),
            });
        }

        if self.url.len() > 2048 {
            return Err(ValidationError {
                field: "url".into(),
                reason: "Track URL too long (max 2048 chars)".into(),
            });
        }

        if !URL_RE.is_match(&self.url) {
            return Err(ValidationError {
                field: "url".into(),
                reason: "Invalid URL (must start with http:// or https://)".into(),
            });
        }

        Ok(())
    }
}

// ============================================================================
// Generic validators
// ============================================================================

/// Validates volume is in [0.0, 1.0] range
pub fn validate_volume(volume: f32) -> ValidateResult<()> {
    if volume < 0.0 || volume > 1.0 {
        return Err(ValidationError {
            field: "volume".into(),
            reason: "Volume must be between 0.0 and 1.0".into(),
        });
    }
    Ok(())
}

/// Validates service name is known
pub fn validate_service_name(service: &str) -> ValidateResult<()> {
    match service {
        "spotify" | "shikimori" | "spotify_client" => Ok(()),
        _ => Err(ValidationError {
            field: "service".into(),
            reason: format!("Unknown service '{}'. Must be one of: spotify, shikimori", service),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_oauth_code_validation() {
        let valid = SpotifyAuthCodeRequest {
            code: "AwXA9EtHdz5cHB1pU2aCfPPv3P0q4RWW-6UF_2g_HH8.7FJlxfIFDK/JsAeQHzKJqCsDL2zFKe6LfT1R3".into(),
        };
        assert!(valid.validate().is_ok());

        let empty = SpotifyAuthCodeRequest {
            code: "".into(),
        };
        assert!(empty.validate().is_err());

        let too_long = SpotifyAuthCodeRequest {
            code: "x".repeat(501),
        };
        assert!(too_long.validate().is_err());
    }

    #[test]
    fn test_volume_validation() {
        assert!(validate_volume(0.5).is_ok());
        assert!(validate_volume(0.0).is_ok());
        assert!(validate_volume(1.0).is_ok());
        assert!(validate_volume(-0.1).is_err());
        assert!(validate_volume(1.1).is_err());
    }

    #[test]
    fn test_service_name_validation() {
        assert!(validate_service_name("spotify").is_ok());
        assert!(validate_service_name("shikimori").is_ok());
        assert!(validate_service_name("unknown").is_err());
    }
}
