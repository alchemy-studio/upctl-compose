use std::env;

pub fn port() -> u16 {
    env::var("UPCTL_PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3005)
}

pub fn gitea_api_base() -> String {
    env::var("GITEA_API_BASE").expect("GITEA_API_BASE env var must be set")
}

pub fn gitea_auth_header() -> String {
    env::var("GITEA_AUTH_HEADER").expect("GITEA_AUTH_HEADER env var must be set")
}

pub fn gitea_owner() -> String {
    env::var("GITEA_OWNER").expect("GITEA_OWNER env var must be set")
}

pub fn gitea_tickets_repo() -> String {
    env::var("GITEA_TICKETS_REPO").unwrap_or_else(|_| "tickets".to_string())
}

pub fn gitea_tickets_api_prefix() -> String {
    format!(
        "{}/repos/{}/{}",
        gitea_api_base().trim_end_matches('/'),
        gitea_owner(),
        gitea_tickets_repo()
    )
}

pub fn gitea_owner_repo_api_prefix(repo_name: &str) -> String {
    format!(
        "{}/repos/{}/{}",
        gitea_api_base().trim_end_matches('/'),
        gitea_owner(),
        repo_name
    )
}

pub fn gitea_web_base() -> String {
    if let Ok(web_base) = env::var("GITEA_WEB_BASE") {
        let trimmed = web_base.trim().trim_end_matches('/').to_string();
        if !trimmed.is_empty() {
            return trimmed;
        }
    }
    gitea_api_base()
        .trim_end_matches('/')
        .trim_end_matches("/api/v1")
        .trim_end_matches('/')
        .to_string()
}

pub fn repo_url_matches_configured_gitea(repo_url: &str) -> bool {
    let marker = format!("{}/{}/", gitea_web_base(), gitea_owner());
    repo_url.contains(&marker)
}

#[cfg(test)]
mod gitea_config_tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    fn set_gitea_env() {
        env::set_var("GITEA_API_BASE", "http://gitea:3000/api/v1/");
        env::set_var("GITEA_OWNER", "upctl");
        env::set_var("GITEA_TICKETS_REPO", "tickets");
        env::remove_var("GITEA_WEB_BASE");
    }

    #[test]
    fn tickets_prefix_uses_owner_and_repo() {
        let _guard = ENV_LOCK.lock().unwrap();
        set_gitea_env();
        assert_eq!(
            gitea_tickets_api_prefix(),
            "http://gitea:3000/api/v1/repos/upctl/tickets"
        );
    }

    #[test]
    fn archive_match_uses_configured_web_base() {
        let _guard = ENV_LOCK.lock().unwrap();
        set_gitea_env();
        assert!(repo_url_matches_configured_gitea(
            "http://gitea:3000/upctl/e2e-test-repo"
        ));
        assert!(!repo_url_matches_configured_gitea(
            "https://example.invalid/upctl/e2e-test-repo"
        ));
    }
}

pub fn jwt_key() -> Vec<u8> {
    env::var("JWT_KEY")
        .expect("JWT_KEY env var must be set")
        .into_bytes()
}

pub fn data_dir() -> String {
    env::var("DATA_DIR").unwrap_or_else(|_| "./data".to_string())
}

/// Read the stored prompt prefix from disk.
/// Falls back to env var `AGENT_PROMPT_PREFIX`, then to the hardcoded default.
pub fn claude_prompt_prefix() -> String {
    // Try stored file first
    let path = std::path::Path::new(&data_dir()).join("prompt_prefix.txt");
    if path.exists() {
        if let Ok(content) = std::fs::read_to_string(&path) {
            let trimmed = content.trim().to_string();
            if !trimmed.is_empty() {
                return trimmed + "\n\n";
            }
        }
    }
    // Fall back to env var
    env::var("AGENT_PROMPT_PREFIX").unwrap_or_else(|_| "不要进入plan mode，直接干活\n\n".to_string())
}

/// Persist a custom prompt prefix to disk.
/// Returns the actual prefix that will be used (with trailing newlines).
pub fn set_claude_prompt_prefix(text: &str) -> std::io::Result<String> {
    let data_dir = data_dir();
    let dir = std::path::Path::new(&data_dir);
    std::fs::create_dir_all(dir)?;
    let path = dir.join("prompt_prefix.txt");
    let trimmed = text.trim();
    std::fs::write(&path, trimmed)?;
    let result = if trimmed.is_empty() {
        // If empty, remove the file and use default
        let _ = std::fs::remove_file(&path);
        env::var("AGENT_PROMPT_PREFIX").unwrap_or_else(|_| "不要进入plan mode，直接干活\n\n".to_string())
    } else {
        format!("{trimmed}\n\n")
    };
    Ok(result)
}

/// Read the stored memory directory from disk.
/// Falls back to env var `AGENT_MEMORY_DIR`. Returns empty string when unset.
pub fn agent_memory_dir() -> String {
    // Try stored file first
    let path = std::path::Path::new(&data_dir()).join("memory_dir.txt");
    if path.exists() {
        if let Ok(content) = std::fs::read_to_string(&path) {
            let trimmed = content.trim().to_string();
            if !trimmed.is_empty() {
                return trimmed;
            }
        }
    }
    // Fall back to env var
    env::var("AGENT_MEMORY_DIR").unwrap_or_default()
}

/// Persist a custom memory directory to disk.
/// If empty, clears the stored value and falls back to env var.
pub fn set_agent_memory_dir(text: &str) -> std::io::Result<String> {
    let data_dir = data_dir();
    let dir = std::path::Path::new(&data_dir);
    std::fs::create_dir_all(dir)?;
    let path = dir.join("memory_dir.txt");
    let trimmed = text.trim();
    std::fs::write(&path, trimmed)?;
    let result = if trimmed.is_empty() {
        let _ = std::fs::remove_file(&path);
        env::var("AGENT_MEMORY_DIR").unwrap_or_default()
    } else {
        trimmed.to_string()
    };
    Ok(result)
}
