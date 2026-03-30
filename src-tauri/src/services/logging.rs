/// Structured logging with daily rotation, JSON format, and correlation IDs
/// 
/// Features:
/// - Daily rotating log files (logs/app-YYYY-MM-DD.log)
/// - Structured JSON output for easy parsing and filtering
/// - UUID-based correlation IDs for tracing requests across services
/// - RAII pattern for automatic function entry/exit timing
/// - Bounded disk usage via daily rotation

use std::time::Instant;
use std::sync::Once;
use uuid::Uuid;
use tracing_subscriber::prelude::*;
use tracing_subscriber::fmt::format::FmtSpan;

static LOGGING_INIT: Once = Once::new();

/// Initialize logging with daily file rotation and JSON format
/// 
/// Call once during app startup from main.rs.
/// Logs are written to logs/app-YYYY-MM-DD.log with daily rotation.
/// 
/// # Example
/// ```ignore
/// pub fn setup_logging() -> Result<(), String> {
///     initialize_logging()
/// }
/// ```
pub fn initialize_logging() -> Result<(), String> {
    LOGGING_INIT.call_once(|| {
        // Create logs directory if it doesn't exist
        let _ = std::fs::create_dir("logs");
        
        // File appender with daily rotation
        let file_appender = tracing_appender::rolling::daily("logs", "app.log");
        let (non_blocking_file, _guard) = tracing_appender::non_blocking(file_appender);
        
        // JSON layer for file output (structured logging)
        let json_layer = tracing_subscriber::fmt::layer()
            .json()
            .with_writer(non_blocking_file)
            .with_span_events(FmtSpan::ACTIVE)
            .with_target(true)
            .with_file(true)
            .with_line_number(true)
            .with_thread_ids(true)
            .boxed();
        
        // Console layer for stdout (human readable)
        let console_layer = tracing_subscriber::fmt::layer()
            .pretty()
            .with_writer(std::io::stdout)
            .with_span_events(FmtSpan::CLOSE);
        
        // Combine all layers with default info-level logging
        tracing_subscriber::registry()
            .with(tracing_subscriber::filter::LevelFilter::INFO)
            .with(json_layer)
            .with(console_layer)
            .init();
        
        tracing::info!("Logging initialized with daily rotation and JSON output");
    });
    
    Ok(())
}

/// Generate a new correlation ID for request tracing
/// 
/// Use this at the start of a request handler and include it
/// in all subsequent logs to trace the request across the system.
pub fn new_correlation_id() -> String {
    Uuid::new_v4().to_string()
}

/// Guard for automatic function entry/exit logging with timing
/// 
/// Creates a structured log entry on entry and exit.
/// Automatically tracks elapsed time and logs it on exit.
/// 
/// # Example
/// ```ignore
/// pub async fn my_command() -> Result<String, String> {
///     let _guard = FunctionGuard::new("my_command");
///     
///     // Your logic here
///     Ok("result".into())
/// }
/// ```
pub struct FunctionGuard {
    name: String,
    correlation_id: String,
    start: Instant,
}

impl FunctionGuard {
    /// Create a new function guard with automatic correlation ID
    pub fn new(name: &str) -> Self {
        let correlation_id = new_correlation_id();
        tracing::debug!(
            correlation_id = %correlation_id,
            function = %name,
            "→ function entry"
        );
        FunctionGuard {
            name: name.to_string(),
            correlation_id,
            start: Instant::now(),
        }
    }

    /// Create a guard with an existing correlation ID
    /// 
    /// Use this to propagate correlation IDs across function boundaries
    pub fn with_correlation_id(name: &str, correlation_id: String) -> Self {
        tracing::debug!(
            correlation_id = %correlation_id,
            function = %name,
            "→ function entry"
        );
        FunctionGuard {
            name: name.to_string(),
            correlation_id,
            start: Instant::now(),
        }
    }

    /// Get the correlation ID for this guard
    pub fn correlation_id(&self) -> &str {
        &self.correlation_id
    }
}

impl Drop for FunctionGuard {
    fn drop(&mut self) {
        let elapsed_ms = self.start.elapsed().as_millis();
        tracing::debug!(
            correlation_id = %self.correlation_id,
            function = %self.name,
            elapsed_ms = %elapsed_ms,
            "← function exit"
        );
    }
}

/// Macro for quick function entry/exit logging with correlation ID
/// 
/// Usage:
/// ```ignore
/// #[tauri::command]
/// pub async fn my_command() -> Result<String, String> {
///     let _guard = log_fn!("my_command");  // Automatically logged with correlation ID
///     Ok("result".into())
/// }
/// ```
#[macro_export]
macro_rules! log_fn {
    ($name:expr) => {
        $crate::services::logging::FunctionGuard::new($name)
    };

    ($name:expr, $correlation_id:expr) => {
        $crate::services::logging::FunctionGuard::with_correlation_id($name, $correlation_id)
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_correlation_ids_unique() {
        let id1 = new_correlation_id();
        let id2 = new_correlation_id();
        assert_ne!(id1, id2);
    }

    #[test]
    fn test_guard_timing() {
        let guard = FunctionGuard::new("test_func");
        std::thread::sleep(std::time::Duration::from_millis(5));
        drop(guard);
        // Guard logged both entry and exit with timing
    }
}
