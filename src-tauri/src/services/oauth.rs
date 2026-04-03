use serde::{Deserialize, Serialize};
use parking_lot::Mutex;
use chrono::{Utc, Duration, DateTime};

/// Temporary OAuth state with TTL (5 minutes)
/// 
/// Used for PKCE challenge/verifier and CSRF state tokens.
/// Automatically expires after 5 minutes to prevent memory leaks.
#[derive(Debug, Clone)]
struct OAuthStateEntry<T> {
    value: T,
    expires_at: DateTime<Utc>,
}

impl<T> OAuthStateEntry<T> {
    fn new(value: T) -> Self {
        OAuthStateEntry {
            value,
            expires_at: Utc::now() + Duration::minutes(5),
        }
    }

    fn is_expired(&self) -> bool {
        Utc::now() > self.expires_at
    }
}

/// PKCE state storage for OAuth flows with TTL and memory safety
/// 
/// Uses parking_lot::Mutex (no poison risk) instead of std::sync::Mutex.
/// All stored values automatically expire after 5 minutes.
pub struct OAuthMemory {
    code_verifier: Mutex<Option<OAuthStateEntry<String>>>,
    redirect_uri: Mutex<Option<OAuthStateEntry<String>>>,
}

impl OAuthMemory {
    pub fn new() -> Self {
        OAuthMemory {
            code_verifier: Mutex::new(None),
            redirect_uri: Mutex::new(None),
        }
    }
}

impl Default for OAuthMemory {
    fn default() -> Self {
        Self::new()
    }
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

/// Helper to store PKCE verifier and redirect URI in memory with TTL
/// 
/// Both values will be automatically invalidated after 5 minutes.
pub fn store_pkce_memory(
    mem: &OAuthMemory,
    verifier: String,
    redirect_uri: String,
) {
    let mut code_verifier_lock = mem.code_verifier.lock();
    *code_verifier_lock = Some(OAuthStateEntry::new(verifier));
    
    let mut redirect_uri_lock = mem.redirect_uri.lock();
    *redirect_uri_lock = Some(OAuthStateEntry::new(redirect_uri));
    
    tracing::debug!("PKCE state stored (TTL: 5 minutes)");
}

/// Helper to retrieve and clear PKCE verifier from memory
/// 
/// Returns error if verifier is missing or expired.
pub fn consume_pkce_verifier(mem: &OAuthMemory) -> Result<String, String> {
    let mut code_verifier_lock = mem.code_verifier.lock();
    
    match code_verifier_lock.take() {
        Some(entry) if !entry.is_expired() => Ok(entry.value),
        Some(_) => {
            tracing::warn!("PKCE verifier expired");
            Err("PKCE verifier expired (5 minute TTL exceeded)".to_string())
        }
        None => {
            tracing::warn!("PKCE verifier missing");
            Err("Missing PKCE verifier".to_string())
        }
    }
}

/// Helper to retrieve and clear redirect URI from memory
/// 
/// Returns error if redirect URI is missing or expired.
pub fn consume_redirect_uri(mem: &OAuthMemory) -> Result<String, String> {
    let mut redirect_uri_lock = mem.redirect_uri.lock();
    
    match redirect_uri_lock.take() {
        Some(entry) if !entry.is_expired() => Ok(entry.value),
        Some(_) => {
            tracing::warn!("Redirect URI expired");
            Err("Redirect URI expired (5 minute TTL exceeded)".to_string())
        }
        None => {
            tracing::warn!("Redirect URI missing");
            Err("Missing redirect URI".to_string())
        }
    }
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
        tracing::error!(status = %status, "Token exchange failed");
        return Err(format!("Token exchange failed: status={status}, body={body}"));
    }

    resp.json::<TokenResponse>()
        .await
        .map_err(|e| format!("Failed to parse token response: {e}"))
}

/// Store tokens in database with expiration time (placeholder for Phase 3+)
/// Phase 3+ will implement proper credential storage via tauri-plugin-sql
pub async fn store_tokens(
    _service: &str,
    _token_response: TokenResponse,
) -> Result<(), String> {
    tracing::debug!("store_tokens: Phase 3+ will implement credential storage");
    Ok(())
}

/// Refresh an access token using a refresh token (placeholder for Phase 3+)
/// Phase 3+ will implement proper token refresh via tauri-plugin-sql
pub async fn refresh_token(
    _service: &str,
    _token_url: &str,
    _client_id: String,
) -> Result<String, String> {
    Err("Token refresh not yet implemented (Phase 3+ feature)".to_string())
}

/// Ensure we have a valid, non-expired access token, refreshing if necessary (placeholder for Phase 3+)
/// Phase 3+ will implement proper token management via tauri-plugin-sql
pub async fn ensure_access_token(
    _service: &str,
    _token_url: &str,
    _client_id: String,
) -> Result<String, String> {
    Err("ensure_access_token not yet implemented (Phase 3+ feature)".to_string())
}
