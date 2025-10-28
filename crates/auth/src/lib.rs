//! Authentication and authorization
//!
//! Provides:
//! - User management
//! - WebAuthn MFA
//! - OAuth2 (GitHub)
//! - Session management

pub mod users;
pub mod webauthn;
pub mod oauth;
pub mod session;

/// Result type for auth operations
pub type Result<T> = std::result::Result<T, Error>;

/// Error types for authentication
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Authentication failed")]
    AuthenticationFailed,

    #[error("Authorization failed")]
    AuthorizationFailed,

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("WebAuthn error: {0}")]
    WebAuthn(String),

    #[error("OAuth error: {0}")]
    OAuth(String),
}
