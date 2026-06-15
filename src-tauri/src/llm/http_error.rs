//! Shared HTTP-status → error-category mapping.
//!
//! Both the streaming gateway (`GatewayError`) and the model-catalog
//! fetchers (`ProviderError`) classify non-2xx responses the same way.
//! Keeping the policy here means a change to how a status is classified
//! (e.g. treating 408 as retryable) lands in both error types at once;
//! each error enum converts from `HttpErrorKind` via a `From` impl next
//! to its definition.

use reqwest::StatusCode;

/// Longest error-body excerpt kept when mapping an HTTP failure. Provider
/// error bodies can be multi-KB HTML pages; the UI shows a line or two.
const ERROR_BODY_MAX_CHARS: usize = 300;

pub enum HttpErrorKind {
    Unauthorized(String),
    RateLimited(String),
    BadRequest(String),
    ServerError(String),
}

/// Classify a non-2xx response. Truncates `body`, so callers can pass the
/// raw response text.
pub fn classify_http_error(status: StatusCode, body: &str) -> HttpErrorKind {
    let body: String = body.chars().take(ERROR_BODY_MAX_CHARS).collect();
    if status == StatusCode::UNAUTHORIZED || status == StatusCode::FORBIDDEN {
        HttpErrorKind::Unauthorized(body)
    } else if status == StatusCode::TOO_MANY_REQUESTS {
        HttpErrorKind::RateLimited(body)
    } else if status.is_client_error() {
        HttpErrorKind::BadRequest(format!("{status}: {body}"))
    } else {
        HttpErrorKind::ServerError(format!("{status}: {body}"))
    }
}
