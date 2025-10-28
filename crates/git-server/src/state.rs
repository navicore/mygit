//! Application state and configuration

use std::path::PathBuf;

#[derive(Clone)]
pub struct AppState {
    /// Base path for repository storage
    #[allow(dead_code)] // Will be used in future phases
    pub repo_base_path: PathBuf,
}

impl AppState {
    pub async fn new() -> anyhow::Result<Self> {
        // TODO: Load from config
        let repo_base_path = PathBuf::from("./repos");

        // Ensure repo directory exists
        tokio::fs::create_dir_all(&repo_base_path).await?;

        Ok(Self { repo_base_path })
    }
}
