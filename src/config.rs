use crate::error::BotError;
use once_cell::sync::Lazy;

/// Bot Configuration - All settings loaded from environment
pub struct Config {
    // Telegram API credentials
    pub api_id: i32,
    pub api_hash: String,
    pub bot_token: String,
    pub string_session: String,
    pub bot_username: String,
    
    // Owner settings
    pub owner_id: i64,
    pub owner_username: String,
    
    // Channel/Group IDs for logs and support
    pub logs_channel_id: i64,
    pub support_group: String,
    pub support_channel: String,
    
    // Database
    pub mongodb_uri: String,
    
    // Bot behavior
    pub max_queue_size: usize,
    pub download_workers: usize,
    pub cache_ttl_seconds: u64,
    pub max_song_duration_minutes: u64,
}

// Stylish project info constants
pub static PROJECT_NAME: Lazy<String> = Lazy::new(|| crate::fonts::stylish_bold("SecretMusicBot"));
pub static PROJECT_VERSION: Lazy<String> = Lazy::new(|| "1.0.0".to_string());

impl Config {
    /// Load configuration from environment variables
    pub fn from_env() -> Result<Self, BotError> {
        dotenvy::dotenv().ok();
        
        let api_id = std::env::var("API_ID")
            .map_err(|_| BotError::Config("API_ID not set".into()))?
            .parse::<i32>()
            .map_err(|_| BotError::Config("API_ID must be a number".into()))?;
        
        let api_hash = std::env::var("API_HASH")
            .map_err(|_| BotError::Config("API_HASH not set".into()))?;
        
        let bot_token = std::env::var("BOT_TOKEN").unwrap_or_default();
        let string_session = std::env::var("STRING_SESSION").unwrap_or_default();
        
        // Must have at least one auth method
        if bot_token.is_empty() && string_session.is_empty() {
            return Err(BotError::Config(
                "Either BOT_TOKEN or STRING_SESSION must be set".into()
            ));
        }
        
        let bot_username = std::env::var("BOT_USERNAME")
            .unwrap_or_else(|_| "SecretMusicBot".to_string());
        
        let owner_id = std::env::var("OWNER_ID")
            .unwrap_or_else(|_| "8787161568".to_string())
            .parse::<i64>()
            .map_err(|_| BotError::Config("OWNER_ID must be a number".into()))?;
        
        let owner_username = std::env::var("OWNER_USERNAME")
            .unwrap_or_else(|_| "its_me_secret".to_string());
        
        let logs_channel_id = std::env::var("LOGS_CHANNEL_ID")
            .unwrap_or_else(|_| "0".to_string())
            .parse::<i64>()
            .map_err(|_| BotError::Config("LOGS_CHANNEL_ID must be a number".into()))?;
        
        let support_group = std::env::var("SUPPORT_GROUP")
            .unwrap_or_else(|_| "OliviaSupportChat".to_string());
        
        let support_channel = std::env::var("SUPPORT_CHANNEL")
            .unwrap_or_else(|_| "OliviaBots".to_string());
        
        let mongodb_uri = std::env::var("MONGODB_URI")
            .unwrap_or_else(|_| "mongodb://localhost:27017/secret_music_bot".to_string());
        
        let max_queue_size = std::env::var("MAX_QUEUE_SIZE")
            .unwrap_or_else(|_| "200".to_string())
            .parse::<usize>()
            .map_err(|_| BotError::Config("MAX_QUEUE_SIZE must be a number".into()))?;
        
        let download_workers = std::env::var("DOWNLOAD_WORKERS")
            .unwrap_or_else(|_| "4".to_string())
            .parse::<usize>()
            .map_err(|_| BotError::Config("DOWNLOAD_WORKERS must be a number".into()))?;
        
        let cache_ttl_seconds = std::env::var("CACHE_TTL_SECONDS")
            .unwrap_or_else(|_| "3600".to_string())
            .parse::<u64>()
            .map_err(|_| BotError::Config("CACHE_TTL_SECONDS must be a number".into()))?;
        
        let max_song_duration_minutes = std::env::var("MAX_SONG_DURATION_MINUTES")
            .unwrap_or_else(|_| "15".to_string())
            .parse::<u64>()
            .map_err(|_| BotError::Config("MAX_SONG_DURATION_MINUTES must be a number".into()))?;
        
        Ok(Config {
            api_id,
            api_hash,
            bot_token,
            string_session,
            bot_username,
            owner_id,
            owner_username,
            logs_channel_id,
            support_group,
            support_channel,
            mongodb_uri,
            max_queue_size,
            download_workers,
            cache_ttl_seconds,
            max_song_duration_minutes,
        })
    }
    
    /// Check if user is owner
    pub fn is_owner(&self, user_id: i64) -> bool {
        user_id == self.owner_id
    }
}
