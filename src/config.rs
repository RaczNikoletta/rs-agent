use anyhow::{Context, Result};

const DEFAULT_MODEL: &str = "gemini-4-hydrogen";

#[derive(Clone)]
pub struct Config {
    pub api_key: String,
    pub model: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let api_key = std::env::var("GEMINI_API_KEY")
            .context("GEMINI_API_KEY is not set")?;

        let model = std::env::var("RS_AGENT_MODEL")
            .unwrap_or_else(|_| DEFAULT_MODEL.to_string());

        Ok(Self { api_key, model })
    }

    impl std::fmt::Debug for Config {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("Config")
                .field("api_key", &"***")
                .field("model", &self.model)
                .finish()
        }
    }
}