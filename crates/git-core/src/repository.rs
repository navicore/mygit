//! Repository management and operations

use crate::Result;
use std::path::{Path, PathBuf};

/// Represents a Git repository
pub struct Repository {
    path: PathBuf,
    inner: gix::Repository,
}

impl Repository {
    /// Open an existing repository
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let inner = gix::open(&path)?;
        Ok(Self { path, inner })
    }

    /// Initialize a new bare repository
    pub fn init_bare(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let inner = gix::init_bare(&path)?;
        Ok(Self { path, inner })
    }

    /// Get the repository path
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Get the underlying gitoxide repository
    pub fn inner(&self) -> &gix::Repository {
        &self.inner
    }
}
