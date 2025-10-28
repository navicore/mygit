//! Core Git operations using gitoxide
//!
//! This crate provides abstractions over gitoxide for repository operations,
//! object storage, and Git protocol handling.

pub mod repository;
pub mod objects;
pub mod refs;

pub use gix;

/// Result type for git-core operations
pub type Result<T> = std::result::Result<T, Error>;

/// Error types for Git operations
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Repository open error: {0}")]
    RepositoryOpen(#[from] gix::open::Error),

    #[error("Repository init error: {0}")]
    RepositoryInit(#[from] gix::init::Error),

    #[error("Git operation failed: {0}")]
    GitOperation(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}
