use serde::{Deserialize, Serialize};
use crate::services::database::{Database, UserCredentials};
use chrono::{Utc, Duration};

/// PKCE state storage for OAuth flows
#[derive(Default)]
pub struct OAuthMemory {
    pub code_verifier: std::sync::Mutex<Option<String>>,
    pub redirect_uri: std::sync::Mutex<Option<String>>,
}

/// Standard token response from OAuth providers
#[derive(Serialize, Deserialize, Clone)]
pub struct TokenResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: i64,
    pub refresh_token: Option<String>,
}

/// Generate PKCE challenge and verifier
pub fn generate_pkce() -> (String, String) {
    let (challenge, verifier) = oauth2::PkceCodeChallenge::new_random_sha256();
    (
        challenge.as_str().to_string(),
        verifier.secret().to_string(),
    )
}

/// Generate CSRF state token
pub fn generate_state() -> String {
    oauth2::CsrfToken::new_random().secret().to_string()
}

/// Helper to store PKCE verifier and redirect URI in memory
pub fn store_pkce_memory(
    mem: &OAuthMemory,
    verifier: String,
    redirect_uri: String,
) {
    *mem.code_verifier.lock().unwrap() = Some(verifier);
    *mem.redirect_uri.lock().unwrap() = Some(redirect_uri);
}

/// Helper to retrieve and clear PKCE verifier from memory
pub fn consume_pkce_verifier(mem: &OAuthMemory) -> Result<String, String> {
    mem.code_verifier
        .lock()
        .unwrap()
        .take()
        .ok_or_else(|| "Missing code verifier".to_string())
}

/// Helper to retrieve and clear redirect URI from memory
pub fn consume_redirect_uri(mem: &OAuthMemory) -> Result<String, String> {
    mem.redirect_uri
        .lock()
        .unwrap()
        .take()
        .ok_or_else(|| "Missing redirect uri".to_string())
}

/// Exchange OAuth code for access token using PKCE
pub async fn exchange_oauth_code(
    token_url: &str,
    code: String,
    client_id: String,
    code_verifier: String,
    redirect_uri: String,
) -> Result<TokenResponse, String> {
    let client = reqwest::Client::new();
    let params = [
        ("grant_type", "authorization_code"),
        ("code", code.as_str()),
        ("redirect_uri", redirect_uri.as_str()),
        ("client_id", client_id.as_str()),
        ("code_verifier", code_verifier.as_str()),
    ];

    let resp = client
        .post(token_url)
        .form(&params)
        .send()
        .await
        .map_err(|e| format!("Token exchange request failed: {e}"))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("Token exchange failed: status={status}, body={body}"));
    }

    resp.json::<TokenResponse>()
        .await
        .map_err(|e| format!("Failed to parse token response: {e}"))
}

/// Store tokens in database with expiration time
pub async fn store_tokens(
    db: &Database,
    service: &str,
    token_response: TokenResponse,
) -> Result<(), String> {
    let expires_at = Utc::now() + Duration::seconds(token_response.expires_in);
    db.save_credentials(UserCredentials {
        service: service.into(),
        access_token: token_response.access_token,
        refresh_token: token_response.refresh_token,
        expires_at: Some(expires_at.timestamp()),
    })
    .await
    .map_err(|e| e.to_string())
}

/// Refresh an access token using a refresh token
pub async fn refresh_token(
    db: &Database,
    service: &str,
    token_url: &str,
    client_id: String,
) -> Result<String, String> {
    let token_row = db
        .get_credentials(service)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("{service} not authenticated"))?;

    let refresh = token_row
        .refresh_token
        .ok_or_else(|| "No refresh token stored. Re-authenticate.".to_string())?;

    let client = reqwest::Client::new();
    let params = [
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh.as_str()),
        ("client_id", client_id.as_str()),
    ];

    let resp = client
        .post(token_url)
        .form(&params)
        .send()
        .await
        .map_err(|e| format!("Token refresh request failed: {e}"))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("Token refresh failed: status={status}, body={body}"));
    }

    let tr: TokenResponse = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse token response: {e}"))?;

    store_tokens(db, service, tr.clone()).await?;

    Ok(tr.access_token)
}

/// Ensure we have a valid, non-expired access token, refreshing if necessary
pub async fn ensure_access_token(
    db: &Database,
    service: &str,
    token_url: &str,
    client_id: String,
) -> Result<String, String> {
    if let Some(row) = db
        .get_credentials(service)
        .await
        .map_err(|e| e.to_string())?
    {
        if let Some(exp) = row.expires_at {
            // Use token if it expires more than 60 seconds from now
            if Utc::now().timestamp() < exp - 60 {
                return Ok(row.access_token);
            }
        }
        // Token expired or expiring soon, refresh it
        return refresh_token(db, service, token_url, client_id).await;
    }

    Err(format!("{service} not authenticated"))
}
