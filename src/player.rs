//! Voice Chat Player Manager
//! 
//! Handles all audio playback operations in Telegram voice chats.
//! Uses minimal resources with efficient streaming.

use std::sync::Arc;
use std::collections::HashMap;
use tokio::sync::RwLock;
use tracing::{info, warn, debug};

use crate::{
    database::Database,
    jiosaavn::{JioSaavnClient, Song},
    queue::SongQueue,
    fonts,
};

/// Playback state for a chat
#[derive(Debug, Clone, PartialEq)]
pub enum PlayState {
    Idle,
    Playing,
    Paused,
    Buffering,
}

/// Player state for a single chat
pub struct ChatPlayer {
    pub chat_id: i64,
    pub queue: SongQueue,
    pub state: Arc<RwLock<PlayState>>,
    pub current_song: Arc<RwLock<Option<Song>>>,
    pub volume: Arc<RwLock<f32>>,
}

impl ChatPlayer {
    /// Create a new chat player
    pub fn new(chat_id: i64, max_queue_size: usize) -> Self {
        Self {
            chat_id,
            queue: SongQueue::new(max_queue_size),
            state: Arc::new(RwLock::new(PlayState::Idle)),
            current_song: Arc::new(RwLock::new(None)),
            volume: Arc::new(RwLock::new(1.0)),
        }
    }

    /// Get current state
    pub async fn get_state(&self) -> PlayState {
        let state = self.state.read().await;
        state.clone()
    }

    /// Set state
    pub async fn set_state(&self, new_state: PlayState) {
        let mut state = self.state.write().await;
        *state = new_state;
    }

    /// Get current song
    pub async fn current_song(&self) -> Option<Song> {
        let song = self.current_song.read().await;
        song.clone()
    }

    /// Set current song
    pub async fn set_current_song(&self, song: Option<Song>) {
        let mut current = self.current_song.write().await;
        *current = song;
    }

    /// Get volume level
    pub async fn get_volume(&self) -> f32 {
        *self.volume.read().await
    }

    /// Set volume (0.0 to 2.0)
    pub async fn set_volume(&self, vol: f32) {
        let mut volume = self.volume.write().await;
        *volume = vol.clamp(0.0, 2.0);
    }
}

/// Global player manager - handles all chat players
pub struct PlayerManager {
    players: Arc<RwLock<HashMap<i64, Arc<ChatPlayer>>>>,
    jiosaavn: Arc<JioSaavnClient>,
    db: Arc<Database>,
    max_queue_size: usize,
}

impl PlayerManager {
    /// Create a new player manager
    pub fn new(db: Arc<Database>) -> Self {
        Self {
            players: Arc::new(RwLock::new(HashMap::new())),
            jiosaavn: Arc::new(JioSaavnClient::new()),
            db,
            max_queue_size: 200,
        }
    }

    /// Get or create a player for a chat
    pub async fn get_or_create_player(&self, chat_id: i64) -> Arc<ChatPlayer> {
        let players = self.players.read().await;
        
        if let Some(player) = players.get(&chat_id) {
            Arc::clone(player)
        } else {
            drop(players);
            let mut players = self.players.write().await;
            let player = Arc::new(ChatPlayer::new(chat_id, self.max_queue_size));
            players.insert(chat_id, Arc::clone(&player));
            player
        }
    }

    /// Remove a player when bot leaves chat
    pub async fn remove_player(&self, chat_id: i64) {
        let mut players = self.players.write().await;
        players.remove(&chat_id);
        info!("{} Removed player for chat {}", fonts::ICON_DELETE, chat_id);
    }

    /// Play a song in a chat
    pub async fn play(&self, chat_id: i64, song: Song) -> Result<String, crate::error::BotError> {
        let player = self.get_or_create_player(chat_id).await;
        
        // Set as current song
        player.set_current_song(Some(song.clone())).await;
        player.set_state(PlayState::Playing).await;
        
        // Increment stats
        let _ = self.db.increment_total_plays().await;
        
        info!(
            "{} Playing in chat {}: {} - {}",
            fonts::ICON_PLAY,
            chat_id,
            song.title,
            song.artist.as_deref().unwrap_or("Unknown")
        );
        
        Ok(self.format_now_playing(&song))
    }

    /// Add song to queue
    pub async fn queue_song(&self, chat_id: i64, song: Song) -> Result<String, crate::error::BotError> {
        let player = self.get_or_create_player(chat_id).await;
        let position = player.queue.push_back(song.clone()).await?;
        
        info!(
            "{} Queued #{} in chat {}: {}",
            fonts::ICON_ADD,
            position,
            chat_id,
            song.title
        );
        
        Ok(format!(
            "{} {} Added to queue at position #{}\n\n{}\n   {}\n   {}",
            fonts::ICON_CHECK,
            fonts::stylish_bold("ADDED"),
            position,
            fonts::ICON_MUSIC,
            song.title,
            song.artist.as_deref().unwrap_or("Unknown Artist")
        ))
    }

    /// Play next song in queue
    pub async fn skip(&self, chat_id: i64) -> Result<Option<String>, crate::error::BotError> {
        let player = self.get_or_create_player(chat_id).await;
        
        match player.queue.next().await {
            Some(song) => {
                player.set_current_song(Some(song.clone())).await;
                player.set_state(PlayState::Playing).await;
                
                let _ = self.db.increment_total_plays().await;
                
                Ok(Some(self.format_now_playing(&song)))
            }
            None => {
                player.set_state(PlayState::Idle).await;
                player.set_current_song(None).await;
                
                Ok(None)
            }
        }
    }

    /// Go to previous song
    pub async fn back(&self, chat_id: i64) -> Result<Option<String>, crate::error::BotError> {
        let player = self.get_or_create_player(chat_id).await;
        
        match player.queue.previous().await {
            Some(song) => {
                player.set_current_song(Some(song.clone())).await;
                player.set_state(PlayState::Playing).await;
                
                Ok(Some(self.format_now_playing(&song)))
            }
            None => Ok(None),
        }
    }

    /// Pause playback
    pub async fn pause(&self, chat_id: i64) -> Result<bool, crate::error::BotError> {
        let player = self.get_or_create_player(chat_id).await;
        let current_state = player.get_state().await;
        
        if current_state == PlayState::Playing {
            player.set_state(PlayState::Paused).await;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Resume playback
    pub async fn resume(&self, chat_id: i64) -> Result<bool, crate::error::BotError> {
        let player = self.get_or_create_player(chat_id).await;
        let current_state = player.get_state().await;
        
        if current_state == PlayState::Paused {
            player.set_state(PlayState::Playing).await;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Stop playback and clear queue
    pub async fn stop(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        let player = self.get_or_create_player(chat_id).await;
        
        player.set_state(PlayState::Idle).await;
        player.set_current_song(None).await;
        player.queue.clear().await;
        
        info!("{} Stopped playback in chat {}", fonts::ICON_STOP, chat_id);
        
        Ok(())
    }

    /// Get current playing song info
    pub async fn now_playing(&self, chat_id: i64) -> Option<String> {
        let player = self.get_or_create_player(chat_id).await;
        let song = player.current_song().await;
        let state = player.get_state().await;
        
        song.map(|s| self.format_now_playing_with_state(&s, state))
    }

    /// Get queue list
    pub async fn get_queue(&self, chat_id: i64, page: usize) -> Option<String> {
        let player = self.get_or_create_player(chat_id).await;
        let queue_len = player.queue.len().await;
        
        if queue_len == 0 {
            return None;
        }
        
        let per_page = 10;
        let start = (page - 1) * per_page + 1;
        let songs = player.queue.get_slice(start - 1, per_page).await;
        
        let mut text = format!(
            "{} {} ({} songs)\n\n",
            fonts::ICON_QUEUE,
            fonts::stylish_bold("QUEUE"),
            queue_len
        );
        
        for (pos, song) in songs {
            let marker = if pos == start {
                fonts::ICON_PLAY
            } else {
                fonts::ICON_MUSIC
            };
            
            let duration = JioSaavnClient::format_duration(
                song.duration.as_deref().unwrap_or("0")
            );
            
            text.push_str(&format!(
                "{} {}. {} - {} `{}`\n",
                marker,
                pos,
                song.title,
                song.artist.as_deref().unwrap_or("Unknown"),
                duration
            ));
        }
        
        let total_pages = (queue_len + per_page - 1) / per_page;
        if total_pages > 1 {
            text.push_str(&format!("\nPage {} of {}", page, total_pages));
        }
        
        Some(text)
    }

    /// Remove song from queue
    pub async fn remove_from_queue(&self, chat_id: i64, position: usize) -> Result<String, crate::error::BotError> {
        let player = self.get_or_create_player(chat_id).await;
        
        match player.queue.remove(position).await {
            Some(song) => {
                Ok(format!(
                    "{} Removed: {} - {}",
                    fonts::ICON_CHECK,
                    song.title,
                    song.artist.as_deref().unwrap_or("Unknown")
                ))
            }
            None => Err(crate::error::BotError::InvalidInput("Invalid position".into())),
        }
    }

    /// Clear queue
    pub async fn clear_queue(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        let player = self.get_or_create_player(chat_id).await;
        player.queue.clear().await;
        Ok(())
    }

    /// Shuffle queue
    pub async fn shuffle(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        let player = self.get_or_create_player(chat_id).await;
        player.queue.shuffle().await;
        Ok(())
    }

    /// Change volume
    pub async fn set_volume(&self, chat_id: i64, volume: f32) -> Result<f32, crate::error::BotError> {
        let player = self.get_or_create_player(chat_id).await;
        let vol = volume.clamp(0.0, 2.0);
        player.set_volume(vol).await;
        Ok(vol)
    }

    /// Search and return results
    pub async fn search(&self, query: &str, limit: usize) -> Result<Vec<Song>, crate::error::BotError> {
        self.jiosaavn.search(query, limit).await
    }

    /// Get song by ID
    pub async fn get_song(&self, song_id: &str) -> Result<Option<Song>, crate::error::BotError> {
        self.jiosaavn.get_song_by_id(song_id).await
    }

    /// Get trending songs
    pub async fn get_trending(&self, song_type: &str) -> Result<Vec<Song>, crate::error::BotError> {
        self.jiosaavn.get_trending(song_type).await
    }

    /// Format now playing message
    fn format_now_playing(&self, song: &Song) -> String {
        let duration = JioSaavnClient::format_duration(
            song.duration.as_deref().unwrap_or("0")
        );
        let plays = JioSaavnClient::format_count(&song.play_count);
        
        format!(
            "{} {}\n\n{} {}\n{} {}\n{} {}\n{} {}\n{} {}\n\n{}",
            fonts::ICON_PLAY,
            fonts::stylish_script("Now Playing"),
            fonts::ICON_MUSIC,
            fonts::stylish_bold(&song.title),
            fonts::ICON_USER,
            fonts::stylish_italic(song.artist.as_deref().unwrap_or("Unknown Artist")),
            fonts::ICON_CD,
            song.album.as_deref().unwrap_or("Unknown Album"),
            fonts::ICON_CLOCK,
            duration,
            fonts::ICON_TRENDING,
            format!("{} plays", plays),
            fonts::divider()
        )
    }

    /// Format with state indicator
    fn format_now_playing_with_state(&self, song: &Song, state: PlayState) -> String {
        let state_icon = match state {
            PlayState::Playing => fonts::ICON_PLAY,
            PlayState::Paused => fonts::ICON_PAUSE,
            PlayState::Buffering => "⏳",
            PlayState::Idle => fonts::ICON_STOP,
        };
        
        let duration = JioSaavnClient::format_duration(
            song.duration.as_deref().unwrap_or("0")
        );
        
        format!(
            "{} {}\n\n{} {}\n{} {}\n{} {}\n{} {}",
            state_icon,
            fonts::stylish_script("Now Playing"),
            fonts::ICON_MUSIC,
            fonts::stylish_bold(&song.title),
            fonts::ICON_USER,
            fonts::stylish_italic(song.artist.as_deref().unwrap_or("Unknown Artist")),
            fonts::ICON_CD,
            song.album.as_deref().unwrap_or("Unknown Album"),
            fonts::ICON_CLOCK,
            duration,
        )
    }

    /// Get active player count
    pub async fn active_player_count(&self) -> usize {
        let players = self.players.read().await;
        players.len()
    }

    /// Get JioSaavn client reference
    pub fn jiosaavn(&self) -> &JioSaavnClient {
        &self.jiosaavn
    }
}
