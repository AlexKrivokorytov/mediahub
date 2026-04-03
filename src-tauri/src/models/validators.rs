use lazy_static::lazy_static;
use regex::Regex;
use std::fmt;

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

pub type ValidateResult<T> = Result<T, ValidationError>;

pub trait ValidateInput {
    fn validate(&self) -> ValidateResult<()>;
}

lazy_static! {
    static ref BEARER_TOKEN_RE: Regex = Regex::new(r"^[a-zA-Z0-9_\-\.]+$").unwrap();
    static ref URL_RE: Regex = Regex::new(r"^https?://").unwrap();
}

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

pub fn validate_volume(volume: f32) -> ValidateResult<()> {
    if !(0.0..=1.0).contains(&volume) {
        return Err(ValidationError {
            field: "volume".into(),
            reason: "Volume must be between 0.0 and 1.0".into(),
        });
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_volume_validation() {
        assert!(validate_volume(0.5).is_ok());
        assert!(validate_volume(0.0).is_ok());
        assert!(validate_volume(1.0).is_ok());
        assert!(validate_volume(-0.1).is_err());
        assert!(validate_volume(1.1).is_err());
    }

    #[test]
    fn test_shikimori_token_validation() {
        let valid = ShikimoriAuthTokenRequest {
            access_token: "token_value-123".into(),
        };
        assert!(valid.validate().is_ok());

        let empty = ShikimoriAuthTokenRequest {
            access_token: "".into(),
        };
        assert!(empty.validate().is_err());
    }

    #[test]
    fn test_track_url_validation() {
        let valid = TrackUrlRequest {
            url: "https://example.com/audio.mp3".into(),
        };
        assert!(valid.validate().is_ok());

        let invalid = TrackUrlRequest {
            url: "file:///tmp/audio.mp3".into(),
        };
        assert!(invalid.validate().is_err());
    }
}
