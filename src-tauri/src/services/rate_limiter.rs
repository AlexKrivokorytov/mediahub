/// Rate limiting infrastructure for preventing abuse
/// 
/// This module provides the design pattern for rate limiting.
/// Full implementation is deferred to Phase 5.
/// 
/// The pattern uses a "token bucket" algorithm:
/// - Each client gets a bucket with N tokens
/// - Each request consumes 1 token
/// - Tokens regenerate at a fixed rate (e.g., 1 token per second)
/// - When bucket is empty, request is rejected

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

/// Represents one client's rate limit state
#[derive(Clone)]
struct ClientLimiter {
    tokens: f32,
    last_refill: SystemTime,
}

impl ClientLimiter {
    fn new(max_tokens: f32) -> Self {
        ClientLimiter {
            tokens: max_tokens,
            last_refill: SystemTime::now(),
        }
    }

    /// Check if request is allowed; consumes token if so
    fn allow_request(&mut self, max_tokens: f32, refill_rate: f32) -> bool {
        let now = SystemTime::now();
        if let Ok(elapsed) = now.duration_since(self.last_refill) {
            let elapsed_secs = elapsed.as_secs_f32();
            self.tokens = (self.tokens + elapsed_secs * refill_rate).min(max_tokens);
            self.last_refill = now;
        }

        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            true
        } else {
            false
        }
    }
}

/// Rate limiter: centralized token bucket manager
pub struct RateLimiter {
    clients: Arc<Mutex<HashMap<String, ClientLimiter>>>,
    max_tokens: f32,
    refill_rate: f32, // tokens per second
}

impl RateLimiter {
    /// Create new rate limiter
    /// 
    /// # Args
    /// - `max_tokens`: Maximum tokens per bucket (burst capacity)
    /// - `refill_rate`: Tokens per second (sustained rate)
    /// 
    /// # Example
    /// ```
    /// // 5 requests max, 1 per second sustained
    /// let limiter = RateLimiter::new(5.0, 1.0);
    /// ```
    pub fn new(max_tokens: f32, refill_rate: f32) -> Self {
        RateLimiter {
            clients: Arc::new(Mutex::new(HashMap::new())),
            max_tokens,
            refill_rate,
        }
    }

    /// Check if client is allowed to proceed
    pub fn allow(&self, client_key: &str) -> bool {
        let mut clients = self.clients.lock().unwrap();
        let limiter = clients
            .entry(client_key.to_string())
            .or_insert_with(|| ClientLimiter::new(self.max_tokens));

        limiter.allow_request(self.max_tokens, self.refill_rate)
    }

    /// Get current token count for debugging
    #[allow(dead_code)]
    pub fn tokens(&self, client_key: &str) -> f32 {
        let clients = self.clients.lock().unwrap();
        clients
            .get(client_key)
            .map(|l| l.tokens)
            .unwrap_or(self.max_tokens)
    }
}

// ============================================================================
// FUTURE: Attribute macro for automatic rate limiting
// ============================================================================
//
// Design (not yet implemented):
//
// ```
// #[rate_limit(key = "spotify_begin_auth", max = 5, per_sec = 1)]
// pub async fn spotify_begin_auth(...) -> Result<String, String> {
//     // Automatically rate-limited: max 5 requests, 1 per second
// }
// ```
//
// How it would work:
// 1. Macro extracts client_key from request (IP, user_id, etc.)
// 2. Checks rate limiter before function body executes
// 3. Returns 429 Too Many Requests if limit exceeded
// 4. Otherwise, function proceeds normally

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rate_limiter_allows_requests() {
        let limiter = RateLimiter::new(3.0, 1.0); // 3 tokens, 1 per second

        assert!(limiter.allow("client1")); // Token 1
        assert!(limiter.allow("client1")); // Token 2
        assert!(limiter.allow("client1")); // Token 3
        assert!(!limiter.allow("client1")); // Bucket empty
    }

    #[test]
    fn test_rate_limiter_separates_clients() {
        let limiter = RateLimiter::new(1.0, 1.0);

        assert!(limiter.allow("client1"));
        assert!(!limiter.allow("client1")); // Exhausted
        assert!(limiter.allow("client2")); // Different bucket
    }
}
