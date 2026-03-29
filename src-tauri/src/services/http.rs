/// Generic HTTP client for making API calls
/// 
/// This module provides reusable patterns for HTTP communication.
/// Instead of duplicating HTTP logic in each command, use these helpers.

use reqwest::{Client, StatusCode};
use serde::de::DeserializeOwned;
use serde::Serialize;
use crate::models::errors::AppError;

/// Generic HTTP client wrapper
pub struct HttpClient {
    client: Client,
}

impl HttpClient {
    /// Create a new HTTP client
    pub fn new() -> Self {
        HttpClient {
            client: Client::new(),
        }
    }

    /// GET request that returns JSON
    /// 
    /// # Example
    /// ```ignore
    /// let playlists: PlaylistResponse = http
    ///     .get_json("https://api.spotify.com/v1/me/playlists", Some(&token))
    ///     .await?;
    /// ```
    pub async fn get_json<T: DeserializeOwned>(
        &self,
        url: &str,
        bearer_token: Option<&str>,
    ) -> Result<T, AppError> {
        let mut req = self.client.get(url);

        if let Some(token) = bearer_token {
            req = req.bearer_auth(token);
        }

        let resp = req
            .send()
            .await
            .map_err(|e| {
                tracing::error!("GET {} failed: {}", url, e);
                AppError::from(e)
            })?;

        Self::handle_response(resp, url).await
    }

    /// POST form data, expect JSON response
    /// 
    /// # Example
    /// ```ignore
    /// let token: TokenResponse = http
    ///     .post_form("https://accounts.spotify.com/api/token", &[
    ///         ("grant_type", "authorization_code"),
    ///         ("code", &auth_code),
    ///     ])
    ///     .await?;
    /// ```
    pub async fn post_form<T: DeserializeOwned>(
        &self,
        url: &str,
        params: &[(&str, &str)],
    ) -> Result<T, AppError> {
        let resp = self
            .client
            .post(url)
            .form(&params.iter().collect::<Vec<_>>())
            .send()
            .await
            .map_err(|e| {
                tracing::error!("POST {} failed: {}", url, e);
                AppError::from(e)
            })?;

        Self::handle_response(resp, url).await
    }

    /// POST JSON body, expect JSON response
    /// 
    /// # Example
    /// ```ignore
    /// let result: ResponseType = http
    ///     .post_json("https://api.example.com/endpoint", &body, Some(&token))
    ///     .await?;
    /// ```
    pub async fn post_json<T: DeserializeOwned, B: Serialize>(
        &self,
        url: &str,
        body: &B,
        bearer_token: Option<&str>,
    ) -> Result<T, AppError> {
        let mut req = self.client.post(url).json(body);

        if let Some(token) = bearer_token {
            req = req.bearer_auth(token);
        }

        let resp = req.send().await.map_err(|e| {
            tracing::error!("POST {} failed: {}", url, e);
            AppError::from(e)
        })?;

        Self::handle_response(resp, url).await
    }

    /// Handle response: check status, parse JSON or error
    async fn handle_response<T: DeserializeOwned>(
        resp: reqwest::Response,
        url: &str,
    ) -> Result<T, AppError> {
        let status = resp.status();

        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            tracing::warn!(
                event = "http_error",
                url = %url,
                status = %status,
                body = %body,
            );

            return Err(AppError::SpotifyApi {
                status: status.as_u16(),
                message: body,
            });
        }

        resp.json::<T>().await.map_err(|e| {
            tracing::error!("Failed to parse JSON from {}: {}", url, e);
            AppError::from(e)
        })
    }

    /// Download file from URL
    pub async fn download_bytes(&self, url: &str) -> Result<Vec<u8>, AppError> {
        let resp = self
            .client
            .get(url)
            .send()
            .await
            .map_err(|e| {
                tracing::error!("Download {} failed: {}", url, e);
                AppError::from(e)
            })?;

        if !resp.status().is_success() {
            return Err(AppError::ServiceUnavailable(format!(
                "Download failed: {}",
                resp.status()
            )));
        }

        resp.bytes()
            .await
            .map(|b| b.to_vec())
            .map_err(|e| {
                tracing::error!("Download {}: read body failed: {}", url, e);
                AppError::from(e)
            })
    }
}

impl Default for HttpClient {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_http_client_creation() {
        let client = HttpClient::new();
        // Just verify it creates without panicking
    }
}
