use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc, Duration};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TokenResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: u64,
    #[serde(default)]
    pub refresh_token: Option<String>,
    #[serde(default)]
    pub scope: Option<String>,
}

impl TokenResponse {
    pub fn expires_at(&self) -> DateTime<Utc> {
        if self.expires_in > 0 {
            Utc::now() + Duration::seconds(self.expires_in as i64)
        } else {
            Utc::now() + Duration::hours(1)
        }
    }

    pub fn is_expired(&self) -> bool {
        self.expires_at() < Utc::now()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredToken {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_at: Option<DateTime<Utc>>,
}

impl From<TokenResponse> for StoredToken {
    fn from(resp: TokenResponse) -> Self {
        let expires_at = resp.expires_at();
        StoredToken {
            access_token: resp.access_token,
            refresh_token: resp.refresh_token,
            expires_at: Some(expires_at),
        }
    }
}
