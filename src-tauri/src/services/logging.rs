/// Logging utilities using RAII pattern for automatic entry/exit logging
/// 
/// This module demonstrates a powerful Rust pattern: using Drop trait
/// to automatically log function exit when the guard goes out of scope.

use std::time::Instant;
use std::fmt;

/// Guard for automatic function entry/exit logging
/// 
/// When created, logs function entry.
/// When dropped (goes out of scope), logs function exit with timing.
/// 
/// # Example
/// ```
/// pub async fn my_function() -> Result<String, String> {
///     let _guard = FunctionGuard::new("my_function");
///     
///     // Your actual logic here
///     Ok("result".into())
///     
///     // When this function returns or panics, guard is dropped
///     // and exit log is automatically emitted
/// }
/// ```
pub struct FunctionGuard {
    name: String,
    start: Instant,
    result_hint: Option<String>,
}

impl FunctionGuard {
    /// Create a new function guard for logging
    pub fn new(name: &str) -> Self {
        tracing::debug!("→ {}", name);
        FunctionGuard {
            name: name.to_string(),
            start: Instant::now(),
            result_hint: None,
        }
    }

    /// Optionally set a hint about what the function will return
    /// This is useful for tracking which branch is taken
    pub fn with_hint(mut self, hint: &str) -> Self {
        self.result_hint = Some(hint.to_string());
        self
    }
}

impl Drop for FunctionGuard {
    fn drop(&mut self) {
        let duration = self.start.elapsed();
        if let Some(hint) = &self.result_hint {
            tracing::debug!("← {} ({:?}) [{}]", self.name, duration, hint);
        } else {
            tracing::debug!("← {} ({:?})", self.name, duration);
        }
    }
}

/// Macro for quick function entry/exit logging
/// 
/// Usage:
/// ```
/// #[tauri::command]
/// pub async fn my_command() -> Result<String, String> {
///     let _guard = log_fn!("my_command");  // Automatically logged on entry/exit
///     Ok("result".into())
/// }
/// ```
#[macro_export]
macro_rules! log_fn {
    ($name:expr) => {
        $crate::services::logging::FunctionGuard::new($name)
    };

    ($name:expr, $hint:expr) => {
        $crate::services::logging::FunctionGuard::new($name).with_hint($hint)
    };
}

/// Event logger for structured events
/// 
/// Usage:
/// ```
/// log_event!("user_login", {
///     "user_id": user.id,
///     "is_oauth": true,
///     "source": "web"
/// });
/// ```
pub struct EventLogger;

impl EventLogger {
    /// Log an info-level event
    pub fn info(event_name: &str, context: &[(&str, &dyn fmt::Display)]) {
        let mut msg = format!(r#"event="{}""#, event_name);
        for (key, value) in context {
            msg.push_str(&format!(r#" {}="{}""#, key, value));
        }
        tracing::info!("{}", msg);
    }

    /// Log a warning-level event
    pub fn warn(event_name: &str, context: &[(&str, &dyn fmt::Display)]) {
        let mut msg = format!(r#"event="{}""#, event_name);
        for (key, value) in context {
            msg.push_str(&format!(r#" {}="{}""#, key, value));
        }
        tracing::warn!("{}", msg);
    }

    /// Log an error-level event
    pub fn error(event_name: &str, context: &[(&str, &dyn fmt::Display)]) {
        let mut msg = format!(r#"event="{}""#, event_name);
        for (key, value) in context {
            msg.push_str(&format!(r#" {}="{}""#, key, value));
        }
        tracing::error!("{}", msg);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_function_guard_timing() {
        let guard = FunctionGuard::new("test_func");
        std::thread::sleep(std::time::Duration::from_millis(10));
        drop(guard);
        // Guard logged both entry and exit
    }
}
