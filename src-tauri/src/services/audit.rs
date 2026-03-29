/// Audit logging for compliance and debugging
/// 
/// Every critical operation (auth, credential access, API calls) should be logged here.
/// These logs can be written to a database table for persistence and compliance audits.

use chrono::Utc;
use serde::Serialize;

/// Audit event types
#[derive(Debug, Clone, Serialize)]
pub enum AuditEventType {
    AuthenticationAttempt,
    AuthenticationSuccess,
    AuthenticationFailure,
    CredentialAccess,
    CredentialUpdate,
    CredentialDelete,
    ApiCallSuccess,
    ApiCallFailure,
    TokenRefresh,
    TokenExpiration,
    SecurityEvent,
}

impl std::fmt::Display for AuditEventType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            AuditEventType::AuthenticationAttempt => write!(f, "auth_attempt"),
            AuditEventType::AuthenticationSuccess => write!(f, "auth_success"),
            AuditEventType::AuthenticationFailure => write!(f, "auth_failure"),
            AuditEventType::CredentialAccess => write!(f, "cred_access"),
            AuditEventType::CredentialUpdate => write!(f, "cred_update"),
            AuditEventType::CredentialDelete => write!(f, "cred_delete"),
            AuditEventType::ApiCallSuccess => write!(f, "api_success"),
            AuditEventType::ApiCallFailure => write!(f, "api_failure"),
            AuditEventType::TokenRefresh => write!(f, "token_refresh"),
            AuditEventType::TokenExpiration => write!(f, "token_expire"),
            AuditEventType::SecurityEvent => write!(f, "security_event"),
        }
    }
}

/// Audit log entry
#[derive(Debug, Clone, Serialize)]
pub struct AuditLog {
    pub timestamp: String,
    pub event_type: String,
    pub service: String,
    pub action: String,
    pub status: String,
    pub details: String,
}

impl AuditLog {
    pub fn new(
        event_type: AuditEventType,
        service: &str,
        action: &str,
        status: &str,
        details: &str,
    ) -> Self {
        AuditLog {
            timestamp: Utc::now().to_rfc3339(),
            event_type: event_type.to_string(),
            service: service.to_string(),
            action: action.to_string(),
            status: status.to_string(),
            details: details.to_string(),
        }
    }

    /// Log authentication success
    pub fn auth_success(service: &str) -> Self {
        Self::new(
            AuditEventType::AuthenticationSuccess,
            service,
            "authenticate",
            "success",
            "User authenticated successfully",
        )
    }

    /// Log authentication failure
    pub fn auth_failure(service: &str, reason: &str) -> Self {
        Self::new(
            AuditEventType::AuthenticationFailure,
            service,
            "authenticate",
            "failure",
            reason,
        )
    }

    /// Log API call
    pub fn api_call(service: &str, endpoint: &str, status_code: u16) -> Self {
        let status = if (200..300).contains(&status_code) {
            "success"
        } else {
            "failure"
        };
        let event = if status == "success" {
            AuditEventType::ApiCallSuccess
        } else {
            AuditEventType::ApiCallFailure
        };
        Self::new(event, service, endpoint, status, &status_code.to_string())
    }

    /// Log to structured logging
    pub fn log(&self) {
        tracing::info!(
            event = "audit",
            event_type = %self.event_type,
            service = %self.service,
            action = %self.action,
            status = %self.status,
            details = %self.details,
            timestamp = %self.timestamp,
        );
    }

    /// Format as JSON for file output
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }
}

// ============================================================================
// Audit logging macros for common operations
// ============================================================================

/// Log authentication event
/// Usage: audit_auth_success!("spotify");
#[macro_export]
macro_rules! audit_auth_success {
    ($service:expr) => {
        $crate::services::audit::AuditLog::auth_success($service).log()
    };
}

/// Log authentication failure
/// Usage: audit_auth_failure!("spotify", "invalid_code");
#[macro_export]
macro_rules! audit_auth_failure {
    ($service:expr, $reason:expr) => {
        $crate::services::audit::AuditLog::auth_failure($service, $reason).log()
    };
}

/// Log API call
/// Usage: audit_api_call!("spotify", "/v1/me/playlists", 200);
#[macro_export]
macro_rules! audit_api_call {
    ($service:expr, $endpoint:expr, $status:expr) => {
        $crate::services::audit::AuditLog::api_call($service, $endpoint, $status).log()
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audit_log_creation() {
        let log = AuditLog::auth_success("spotify");
        assert_eq!(log.service, "spotify");
        assert_eq!(log.status, "success");
        assert!(!log.timestamp.is_empty());
    }

    #[test]
    fn test_audit_log_json() {
        let log = AuditLog::auth_success("spotify");
        let json = log.to_json();
        assert!(json.contains("spotify"));
        assert!(json.contains("success"));
    }
}
