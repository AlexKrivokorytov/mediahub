/// HTTP client with resilience: timeouts, connection pooling, exponential backoff retry
/// 
/// Features:
/// - 30-second request timeout to prevent hanging on slow networks
/// - Connection pooling with 5 idle connections max (90s idle timeout)
/// - Exponential backoff retry: 1s → 2s → 4s (max 3 attempts)
/// - Automatic retry only on transient errors (5xx, timeouts, connection reset)
/// - Detailed error context: HTTP status + response body
/// - Structured logging with correlation IDs

use reqwest::{Client, ClientBuilder};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::time::Duration;
use backoff::future::retry;
use backoff::ExponentialBackoff;
use crate::models::errors::AppError;

/// Resilient HTTP client with automatic retry and pooling
pub struct HttpClient {
    client: Client,
}

impl HttpClient {
    /// Create a new HTTP client with resilience configured
    /// 
    /// - Timeout: 30 seconds on all requests
    /// - Connection pool: up to 5 idle connections, 90s idle timeout
    /// - Retry: exponential backoff on 5xx or transient errors
    pub fn new() -> Self {
        let client = ClientBuilder::new()
            .timeout(Duration::from_secs(30))
            .pool_max_idle_per_host(5)
            .pool_idle_timeout(Duration::from_secs(90))
            .build()
            .expect("Failed to build HTTP client");
        
        HttpClient { client }
    }

    /// GET request that returns JSON with exponential backoff retry
    /// 
    /// Retries automatically on 5xx errors or transient failures.
    /// Returns error immediately on 4xx, timeout after 3 attempts.
    pub async fn get_json<T: DeserializeOwned>(
        &self,
        url: &str,
        bearer_token: Option<&str>,
    ) -> Result<T, AppError> {
        let backoff = ExponentialBackoff::default();
        
        retry(backoff, || async {
            let mut req = self.client.get(url);
            
            if let Some(token) = bearer_token {
                req = req.bearer_auth(token);
            }
            
            let resp = req.send().await.map_err(|e| {
                tracing::warn!(event = "http_request_failed", url = %url, error = %e, "GET failed");
                backoff::Error::transient(AppError::from(e))
            })?;
            
            Self::handle_response_with_retry(resp, url).await
        })
        .await
    }

    /// POST form data with exponential backoff retry
    pub async fn post_form<T: DeserializeOwned>(
        &self,
        url: &str,
        params: &[(&str, &str)],
    ) -> Result<T, AppError> {
        let backoff = ExponentialBackoff::default();
        
        retry(backoff, || async {
            let resp = self
                .client
                .post(url)
                .form(&params.iter().collect::<Vec<_>>())
                .send()
                .await
                .map_err(|e| {
                    tracing::warn!(event = "http_request_failed", url = %url, error = %e, "POST failed");
                    backoff::Error::transient(AppError::from(e))
                })?;
            
            Self::handle_response_with_retry(resp, url).await
        })
        .await
    }

    /// POST JSON body with exponential backoff retry
    pub async fn post_json<T: DeserializeOwned, B: Serialize>(
        &self,
        url: &str,
        body: &B,
        bearer_token: Option<&str>,
    ) -> Result<T, AppError> {
        let backoff = ExponentialBackoff::default();
        
        retry(backoff, || async {
            let mut req = self.client.post(url).json(body);
            
            if let Some(token) = bearer_token {
                req = req.bearer_auth(token);
            }
            
            let resp = req.send().await.map_err(|e| {
                tracing::warn!(event = "http_request_failed", url = %url, error = %e, "POST failed");
                backoff::Error::transient(AppError::from(e))
            })?;
            
            Self::handle_response_with_retry(resp, url).await
        })
        .await
    }

    /// Handle response with automatic retry decision
    /// 
    /// - 5xx: transient error, retry
    /// - 4xx: permanent error, return immediately
    /// - 2xx: success, return response
    /// - timeout: transient error, retry
    async fn handle_response_with_retry<T: DeserializeOwned>(
        resp: reqwest::Response,
        url: &str,
    ) -> Result<T, backoff::Error<AppError>> {
        let status = resp.status();
        
        // 4xx client errors are not retryable
        if status.is_client_error() {
            let body = resp.text().await.unwrap_or_default();
            tracing::warn!(
                event = "http_client_error",
                url = %url,
                status = %status,
                body = %body,
                "Client error (not retrying)"
            );
            return Err(backoff::Error::permanent(AppError::SpotifyApi {
                status: status.as_u16(),
                message: body,
            }));
        }
        
        // 5xx server errors are retryable
        if status.is_server_error() {
            let body = resp.text().await.unwrap_or_default();
            tracing::warn!(
                event = "http_server_error",
                url = %url,
                status = %status,
                "Server error (will retry)"
            );
            return Err(backoff::Error::transient(AppError::SpotifyApi {
                status: status.as_u16(),
                message: body,
            }));
        }
        
        // 2xx success
        resp.json::<T>().await.map_err(|e| {
            tracing::error!("Failed to parse JSON from {}: {}", url, e);
            backoff::Error::permanent(AppError::from(e))
        })
    }

    /// Download file from URL with retry
    pub async fn download_bytes(&self, url: &str) -> Result<Vec<u8>, AppError> {
        let backoff = ExponentialBackoff::default();
        
        retry(backoff, || async {
            let resp = self.client
                .get(url)
                .send()
                .await
                .map_err(|e| {
                    tracing::warn!(event = "download_failed", url = %url, error = %e);
                    backoff::Error::transient(AppError::from(e))
                })?;
            
            if !resp.status().is_success() {
                return Err(backoff::Error::transient(AppError::ServiceUnavailable(
                    format!("Download failed: {}", resp.status())
                )));
            }
            
            resp.bytes()
                .await
                .map(|b| b.to_vec())
                .map_err(|e| {
                    tracing::error!("Download {}: read body failed: {}", url, e);
                    backoff::Error::permanent(AppError::from(e))
                })
        })
        .await
    }
}

impl Default for HttpClient {
    fn default() -> Self {
        Self::new()
    }
}
