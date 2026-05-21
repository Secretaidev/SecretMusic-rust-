//! MongoDB Database Layer
//! 
//! Handles all persistent data storage with minimal server load.
//! Uses efficient indexes and connection pooling.

use mongodb::{
    Client as MongoClient,
    Database as MongoDatabase,
    bson::{doc, Document, oid::ObjectId},
    options::{ClientOptions, FindOptions, IndexOptions},
    IndexModel,
};
use serde::{Deserialize, Serialize};
use tracing::{info, debug};

use crate::jiosaavn::Song;

/// Database wrapper with all collections
pub struct Database {
    client: MongoClient,
    db: MongoDatabase,
}

/// Chat/Guild settings document
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChatSettings {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub chat_id: i64,
    pub chat_type: String,
    pub chat_title: String,
    pub volume: f32,
    pub is_playing: bool,
    pub loop_mode: LoopMode,
    pub shuffle: bool,
    pub auto_play: bool,
    pub lang: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// Loop mode enum
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum LoopMode {
    None,
    One,
    All,
}

/// Played song history
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PlayHistory {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub chat_id: i64,
    pub song_id: String,
    pub song_title: String,
    pub song_artist: String,
    pub duration_secs: u64,
    pub played_by: i64,
    pub played_by_name: String,
    pub played_at: chrono::DateTime<chrono::Utc>,
}

/// User stats/favorites
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UserStats {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub user_id: i64,
    pub username: String,
    pub songs_played: u64,
    pub favorite_songs: Vec<String>,
    pub playlists: Vec<UserPlaylist>,
    pub joined_at: chrono::DateTime<chrono::Utc>,
    pub last_active: chrono::DateTime<chrono::Utc>,
}

/// User playlist
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UserPlaylist {
    pub name: String,
    pub songs: Vec<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// Bot statistics
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BotStats {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub total_plays: u64,
    pub total_chats: u64,
    pub total_users: u64,
    pub active_chats: u64,
    pub uptime_seconds: u64,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl Database {
    /// Connect to MongoDB and initialize collections with indexes
    pub async fn new(uri: &str) -> Result<Self, crate::error::BotError> {
        let mut client_options = ClientOptions::parse(uri).await?;
        client_options.app_name = Some("SecretMusicBot".to_string());
        client_options.max_pool_size = Some(10);
        client_options.min_pool_size = Some(2);
        
        let client = MongoClient::with_options(client_options)?;
        let db = client.database("secret_music_bot");
        
        info!("Connected to MongoDB, initializing indexes...");
        
        // Create indexes for optimal query performance
        Self::create_indexes(&db).await?;
        
        info!("Database indexes created successfully");
        
        Ok(Self { client, db })
    }

    /// Create all necessary indexes
    async fn create_indexes(db: &MongoDatabase) -> Result<(), crate::error::BotError> {
        // Chat settings indexes
        let chat_settings = db.collection::<ChatSettings>("chat_settings");
        let chat_id_index = IndexModel::builder()
            .keys(doc! { "chat_id": 1 })
            .options(IndexOptions::builder().unique(true).build())
            .build();
        chat_settings.create_index(chat_id_index, None).await?;

        // Play history indexes
        let play_history = db.collection::<PlayHistory>("play_history");
        let history_chat_index = IndexModel::builder()
            .keys(doc! { "chat_id": 1, "played_at": -1 })
            .build();
        play_history.create_index(history_chat_index, None).await?;

        // User stats indexes
        let user_stats = db.collection::<UserStats>("user_stats");
        let user_id_index = IndexModel::builder()
            .keys(doc! { "user_id": 1 })
            .options(IndexOptions::builder().unique(true).build())
            .build();
        user_stats.create_index(user_id_index, None).await?;

        Ok(())
    }

    // ═══════════════════════════════════════════
    // CHAT SETTINGS OPERATIONS
    // ═══════════════════════════════════════════

    /// Get or create chat settings
    pub async fn get_chat_settings(&self, chat_id: i64) -> Result<ChatSettings, crate::error::BotError> {
        let collection = self.db.collection::<ChatSettings>("chat_settings");
        
        if let Some(settings) = collection.find_one(doc! { "chat_id": chat_id }, None).await? {
            debug!("Found chat settings for {}", chat_id);
            Ok(settings)
        } else {
            // Create default settings
            let now = chrono::Utc::now();
            let settings = ChatSettings {
                id: None,
                chat_id,
                chat_type: "unknown".to_string(),
                chat_title: "Unknown".to_string(),
                volume: 1.0,
                is_playing: false,
                loop_mode: LoopMode::None,
                shuffle: false,
                auto_play: false,
                lang: "en".to_string(),
                created_at: now,
                updated_at: now,
            };
            
            collection.insert_one(&settings, None).await?;
            info!("Created new chat settings for {}", chat_id);
            Ok(settings)
        }
    }

    /// Update chat settings
    pub async fn update_chat_settings(&self, chat_id: i64, update: Document) -> Result<(), crate::error::BotError> {
        let collection = self.db.collection::<ChatSettings>("chat_settings");
        
        let mut update_doc = update;
        update_doc.insert("updated_at", chrono::Utc::now());
        
        collection.update_one(
            doc! { "chat_id": chat_id },
            doc! { "$set": update_doc },
            None,
        ).await?;
        
        Ok(())
    }

    /// Delete chat settings (when bot is removed)
    pub async fn delete_chat_settings(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        let collection = self.db.collection::<ChatSettings>("chat_settings");
        collection.delete_one(doc! { "chat_id": chat_id }, None).await?;
        Ok(())
    }

    // ═══════════════════════════════════════════
    // PLAY HISTORY OPERATIONS
    // ═══════════════════════════════════════════

    /// Add a song to play history
    pub async fn add_to_history(&self, chat_id: i64, song: &Song, user_id: i64, user_name: &str) -> Result<(), crate::error::BotError> {
        let collection = self.db.collection::<PlayHistory>("play_history");
        
        let history = PlayHistory {
            id: None,
            chat_id,
            song_id: song.id.clone(),
            song_title: song.title.clone(),
            song_artist: song.artist.clone().unwrap_or_default(),
            duration_secs: song.duration.as_ref()
                .and_then(|d| d.parse().ok())
                .unwrap_or(0),
            played_by: user_id,
            played_by_name: user_name.to_string(),
            played_at: chrono::Utc::now(),
        };
        
        collection.insert_one(&history, None).await?;
        Ok(())
    }

    /// Get recent play history for a chat
    pub async fn get_history(&self, chat_id: i64, limit: i64) -> Result<Vec<PlayHistory>, crate::error::BotError> {
        let collection = self.db.collection::<PlayHistory>("play_history");
        
        let options = FindOptions::builder()
            .sort(doc! { "played_at": -1 })
            .limit(limit)
            .build();
        
        let cursor = collection.find(doc! { "chat_id": chat_id }, options).await?;
        let history: Vec<PlayHistory> = cursor.try_collect().await?;
        
        Ok(history)
    }

    // ═══════════════════════════════════════════
    // USER STATS OPERATIONS
    // ═══════════════════════════════════════════

    /// Get or create user stats
    pub async fn get_user_stats(&self, user_id: i64) -> Result<UserStats, crate::error::BotError> {
        let collection = self.db.collection::<UserStats>("user_stats");
        
        if let Some(stats) = collection.find_one(doc! { "user_id": user_id }, None).await? {
            Ok(stats)
        } else {
            let now = chrono::Utc::now();
            let stats = UserStats {
                id: None,
                user_id,
                username: "unknown".to_string(),
                songs_played: 0,
                favorite_songs: Vec::new(),
                playlists: Vec::new(),
                joined_at: now,
                last_active: now,
            };
            
            collection.insert_one(&stats, None).await?;
            Ok(stats)
        }
    }

    /// Increment user's play count
    pub async fn increment_plays(&self, user_id: i64) -> Result<(), crate::error::BotError> {
        let collection = self.db.collection::<UserStats>("user_stats");
        
        collection.update_one(
            doc! { "user_id": user_id },
            doc! { 
                "$inc": { "songs_played": 1 },
                "$set": { "last_active": chrono::Utc::now() }
            },
            None,
        ).await?;
        
        Ok(())
    }

    /// Add song to user's favorites
    pub async fn add_favorite(&self, user_id: i64, song_id: &str) -> Result<bool, crate::error::BotError> {
        let collection = self.db.collection::<UserStats>("user_stats");
        
        let result = collection.update_one(
            doc! { 
                "user_id": user_id,
                "favorite_songs": { "$ne": song_id }
            },
            doc! { 
                "$push": { "favorite_songs": song_id },
                "$set": { "last_active": chrono::Utc::now() }
            },
            None,
        ).await?;
        
        Ok(result.modified_count > 0)
    }

    /// Remove song from favorites
    pub async fn remove_favorite(&self, user_id: i64, song_id: &str) -> Result<(), crate::error::BotError> {
        let collection = self.db.collection::<UserStats>("user_stats");
        
        collection.update_one(
            doc! { "user_id": user_id },
            doc! { 
                "$pull": { "favorite_songs": song_id },
                "$set": { "last_active": chrono::Utc::now() }
            },
            None,
        ).await?;
        
        Ok(())
    }

    // ═══════════════════════════════════════════
    // BOT STATS OPERATIONS
    // ═══════════════════════════════════════════

    /// Get bot statistics
    pub async fn get_bot_stats(&self) -> Result<BotStats, crate::error::BotError> {
        let collection = self.db.collection::<BotStats>("bot_stats");
        
        if let Some(stats) = collection.find_one(doc! {}, None).await? {
            Ok(stats)
        } else {
            let stats = BotStats {
                id: None,
                total_plays: 0,
                total_chats: 0,
                total_users: 0,
                active_chats: 0,
                uptime_seconds: 0,
                updated_at: chrono::Utc::now(),
            };
            
            collection.insert_one(&stats, None).await?;
            Ok(stats)
        }
    }

    /// Increment total plays counter
    pub async fn increment_total_plays(&self) -> Result<(), crate::error::BotError> {
        let collection = self.db.collection::<BotStats>("bot_stats");
        
        collection.update_one(
            doc! {},
            doc! { 
                "$inc": { "total_plays": 1 },
                "$set": { "updated_at": chrono::Utc::now() }
            },
            None,
        ).await?;
        
        Ok(())
    }

    // ═══════════════════════════════════════════
    // UTILITY OPERATIONS
    // ═══════════════════════════════════════════

    /// Count total documents in a collection
    pub async fn count_chats(&self) -> Result<u64, crate::error::BotError> {
        let collection = self.db.collection::<ChatSettings>("chat_settings");
        let count = collection.count_documents(doc! {}, None).await?;
        Ok(count)
    }

    /// Store log message in database backup
    pub async fn store_log(&self, message: &str) -> Result<(), crate::error::BotError> {
        let collection = self.db.collection::<Document>("logs");
        
        let log_doc = doc! {
            "message": message,
            "created_at": chrono::Utc::now(),
        };
        
        collection.insert_one(log_doc, None).await?;
        Ok(())
    }

    /// Health check
    pub async fn health_check(&self) -> Result<bool, crate::error::BotError> {
        self.client.list_database_names().await?;
        Ok(true)
    }
}

use futures::TryStreamExt;
