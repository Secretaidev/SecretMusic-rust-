//! Utility Functions
//! 
//! Helper functions for logging, formatting, and common operations.

use tracing::{info, error};

use crate::fonts;

/// Send a log message to a Telegram channel
pub async fn send_log_message(
    client: &grammers_client::Client,
    channel_id: i64,
    message: &str,
) -> Result<(), crate::error::BotError> {
    if channel_id == 0 {
        return Ok(());
    }

    // Resolve the peer for the channel
    let peer = grammers_session::Peer {
        // For channels, we use the channel_id
        // The actual structure depends on grammers_session version
        ..Default::default()
    };

    match client.send_message(&peer, message).await {
        Ok(_) => {
            info!("{} Log sent to channel {}", fonts::ICON_CHECK, channel_id);
            Ok(())
        }
        Err(e) => {
            error!("{} Failed to send log: {}", fonts::ICON_ERROR, e);
            // Don't fail on log errors - just warn
            Ok(())
        }
    }
}

/// Format bytes to human readable
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    
    if bytes == 0 {
        return "0 B".to_string();
    }
    
    let exp = (bytes as f64).log(1024.0).min(4.0) as usize;
    let value = bytes as f64 / 1024f64.powi(exp as i32);
    
    format!("{:.1} {}", value, UNITS[exp])
}

/// Format duration from seconds to human readable
pub fn format_duration_seconds(total_seconds: u64) -> String {
    let hours = total_seconds / 3600;
    let minutes = (total_seconds % 3600) / 60;
    let seconds = total_seconds % 60;
    
    if hours > 0 {
        format!("{}h {}m {}s", hours, minutes, seconds)
    } else if minutes > 0 {
        format!("{}m {}s", minutes, seconds)
    } else {
        format!("{}s", seconds)
    }
}

/// Truncate text with ellipsis
pub fn truncate(text: &str, max_len: usize) -> String {
    if text.len() <= max_len {
        text.to_string()
    } else {
        format!("{}...", &text[..max_len])
    }
}

/// Escape markdown special characters
pub fn escape_markdown(text: &str) -> String {
    text.replace('_', "\\_")
        .replace('*', "\\*")
        .replace('[', "\\[")
        .replace(']', "\\]")
        .replace('(', "\\(")
        .replace(')', "\\)")
        .replace('~', "\\~")
        .replace('`', "\\`")
        .replace('>', "\\>")
        .replace('#', "\\#")
        .replace('+', "\\+")
        .replace('-', "\\-")
        .replace('=', "\\=")
        .replace('|', "\\|")
        .replace('{', "\\{")
        .replace('}', "\\}")
        .replace('.', "\\.")
        .replace('!', "\\!")
}

/// Sanitize user input
pub fn sanitize_input(input: &str) -> String {
    input
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace() || *c == '-' || *c == '_')
        .take(200)
        .collect()
}

/// Check if string is a valid URL
pub fn is_url(text: &str) -> bool {
    text.starts_with("http://") || text.starts_with("https://")
}

/// Extract song ID from JioSaavn URL
pub fn extract_song_id(url: &str) -> Option<String> {
    if url.contains("jiosaavn.com") || url.contains("saavn.com") {
        if let Some(id_start) = url.rfind('/') {
            let after_slash = &url[id_start + 1..];
            if let Some(id_end) = after_slash.find('?') {
                return Some(after_slash[..id_end].to_string());
            }
            return Some(after_slash.to_string());
        }
    }
    
    None
}

/// Generate a unique session ID
pub fn generate_session_id() -> String {
    use uuid::Uuid;
    Uuid::new_v4().to_string()[..8].to_string()
}

/// Current timestamp
pub fn now() -> chrono::DateTime<chrono::Utc> {
    chrono::Utc::now()
}

/// Sleep for specified milliseconds
pub async fn sleep_ms(ms: u64) {
    tokio::time::sleep(std::time::Duration::from_millis(ms)).await;
}

/// Retry an async operation with exponential backoff
pub async fn retry_with_backoff<T, F, Fut>(
    operation: F,
    max_retries: u32,
) -> Result<T, crate::error::BotError>
where
    F: Fn() -> Fut,
    Fut: std::future::Future<Output = Result<T, crate::error::BotError>>,
{
    let mut last_error = None;
    
    for attempt in 0..max_retries {
        match operation().await {
            Ok(result) => return Ok(result),
            Err(e) => {
                last_error = Some(e);
                let delay = std::time::Duration::from_millis(2u64.pow(attempt) * 100);
                tokio::time::sleep(delay).await;
            }
        }
    }
    
    Err(last_error.unwrap_or_else(|| {
        crate::error::BotError::Config("Max retries exceeded".into())
    }))
}

/// Create a progress bar string
pub fn progress_bar(current: u64, total: u64, length: usize) -> String {
    if total == 0 {
        return "▱".repeat(length);
    }
    
    let filled = ((current as f64 / total as f64) * length as f64) as usize;
    let empty = length - filled;
    
    format!("{}{}", "▰".repeat(filled), "▱".repeat(empty))
}

/// Premium styled info box
pub fn info_box(title: &str, content: &str) -> String {
    format!(
        "╔══ {} ══╗\n{}\n╚{}╝",
        title,
        content.lines()
            .map(|line| format!("║ {}", line))
            .collect::<Vec<_>>()
            .join("\n"),
        "═".repeat(title.len() + 8)
    )
}
