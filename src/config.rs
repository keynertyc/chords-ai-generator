use std::env;

pub struct Config {
    pub openai_api_key: String,
}

impl Config {
    pub fn load() -> Result<Self, String> {
        // Try .env in current directory
        dotenvy::dotenv().ok();

        // Also try .env next to the executable
        if let Ok(exe_path) = env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                dotenvy::from_path(exe_dir.join(".env")).ok();
            }
        }

        let openai_api_key = env::var("OPENAI_API_KEY")
            .map_err(|_| "OPENAI_API_KEY not found. Set it via:\n  1. A .env file next to the executable\n  2. A .env file in the current directory\n  3. Environment variable: export OPENAI_API_KEY=sk-...".to_string())?;

        if openai_api_key == "your_api_key_here" || openai_api_key.is_empty() {
            return Err("Please set a valid OPENAI_API_KEY.".to_string());
        }

        Ok(Self { openai_api_key })
    }
}
