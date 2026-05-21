use thiserror::Error;

/// Premium Error Types for SecretMusicBot
#[derive(Error, Debug)]
pub enum BotError {
    #[error("{0} Configuration error: {0}", crate::fonts::ICON_ERROR)]
    Config(String),
    
    #[error("{0} Database error: {0}", crate::fonts::ICON_ERROR)]
    Database(#[from] mongodb::error::Error),
    
    #[error("{0} Network error: {0}", crate::fonts::ICON_ERROR)]
    Network(#[from] reqwest::Error),
    
    #[error("{0} Serialization error: {0}", crate::fonts::ICON_ERROR)]
    Serialization(#[from] serde_json::Error),
    
    #[error("{0} Telegram error: {0}", crate::fonts::ICON_ERROR)]
    Telegram(String),
    
    #[error("{0} Voice chat error: {0}", crate::fonts::ICON_ERROR)]
    VoiceChat(String),
    
    #[error("{0} Song not found", crate::fonts::ICON_ERROR)]
    SongNotFound,
    
    #[error("{0} Queue is full (max: {0})", crate::fonts::ICON_ERROR)]
    QueueFull(usize),
    
    #[error("{0} Unauthorized access", crate::fonts::ICON_ERROR)]
    Unauthorized,
    
    #[error("{0} Invalid input: {0}", crate::fonts::ICON_ERROR)]
    InvalidInput(String),
    
    #[error("{0} Base64 decode error: {0}", crate::fonts::ICON_ERROR)]
    Base64(#[from] base64::DecodeError),
}
