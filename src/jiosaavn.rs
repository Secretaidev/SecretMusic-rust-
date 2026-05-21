//! JioSaavn API Client
//! 
//! Handles all music-related API calls to JioSaavn.
//! No cookies required - uses public API endpoints.

use std::sync::Arc;

use reqwest::Client;
use serde::{Deserialize, Serialize};
use tracing::{debug, info};
use moka::future::Cache;

use crate::error::BotError;

const JIOSAAVN_API_BASE: &str = "https://www.jiosaavn.com/api.php";
const JIOSAAVN_SEARCH: &str = "https://www.jiosaavn.com/api.php?__call=autocomplete.get&_format=json&_marker=0&cc=in&includeMetaTags=1&query=";
const JIOSAAVN_SONG_DETAILS: &str = "https://www.jiosaavn.com/api.php?__call=song.getDetails&cc=in&_marker=0%3F_marker%3D0&_format=json&pids=";
const JIOSAAVN_ALBUM_DETAILS: &str = "https://www.jiosaavn.com/api.php?__call=content.getAlbumDetails&_format=json&cc=in&_marker=0%3F_marker%3D0&albumid=";
const JIOSAAVN_PLAYLIST_DETAILS: &str = "https://www.jiosaavn.com/api.php?__call=playlist.getDetails&_format=json&cc=in&_marker=0%3F_marker%3D0&listid=";
const JIOSAAVN_TOP_SEARCHES: &str = "https://www.jiosaavn.com/api.php?__call=content.getTopSearches&_format=json&_marker=0&cc=in";
const JIOSAAVN_TRENDING: &str = "https://www.jiosaavn.com/api.php?__call=content.getTrending&_format=json&_marker=0&cc=in&type=";
const JIOSAAVN_LYRICS: &str = "https://www.jiosaavn.com/api.php?__call=lyrics.getLyrics&ctx=web6dot0&api_version=4&_format=json&_marker=0&lyrics_id=";

/// HTTP Client wrapper for JioSaavn API
pub struct JioSaavnClient {
    client: Client,
    cache: Arc<Cache<String, Vec<Song>>>,
}

/// Song information structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Song {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub header_desc: String,
    #[serde(rename = "type")]
    pub song_type: String,
    pub perma_url: String,
    pub image: String,
    pub language: String,
    pub year: String,
    #[serde(rename = "play_count")]
    pub play_count: String,
    #[serde(rename = "explicit_content")]
    pub explicit_content: String,
    #[serde(rename = "list_count")]
    pub list_count: String,
    #[serde(rename = "list_type")]
    pub list_type: String,
    #[serde(rename = "more_info")]
    pub more_info: MoreInfo,
    pub media_url: Option<String>,
    pub duration: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MoreInfo {
    #[serde(default)]
    pub music: String,
    #[serde(default)]
    pub album_id: String,
    #[serde(default)]
    pub album: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub label_id: String,
    #[serde(default)]
    pub origin: String,
    #[serde(default)]
    pub is_dolby_content: bool,
    #[serde(default)]
    #[serde(rename = "320kbps")]
    pub kbps_320: String,
    #[serde(default)]
    #[serde(rename = "encrypted_media_url")]
    pub encrypted_media_url: String,
    #[serde(default)]
    #[serde(rename = "encrypted_drm_media_url")]
    pub encrypted_drm_media_url: String,
    #[serde(default)]
    pub duration: String,
    #[serde(default)]
    #[serde(rename = "rights")]
    pub rights: Rights,
    #[serde(default)]
    #[serde(rename = "cache_state")]
    pub cache_state: String,
    #[serde(default)]
    #[serde(rename = "has_lyrics")]
    pub has_lyrics: String,
    #[serde(default)]
    pub lyrics_snippet: String,
    #[serde(default)]
    #[serde(rename = "starred")]
    pub starred: String,
    #[serde(default)]
    #[serde(rename = "copyright_text")]
    pub copyright_text: String,
    #[serde(default)]
    #[serde(rename = "artistMap")]
    pub artist_map: ArtistMap,
    #[serde(default)]
    #[serde(rename = "release_date")]
    pub release_date: String,
    #[serde(default)]
    #[serde(rename = "vcode")]
    pub vcode: String,
    #[serde(default)]
    #[serde(rename = "vlink")]
    pub vlink: String,
    #[serde(default)]
    #[serde(rename = "primary_artists")]
    pub primary_artists: String,
    #[serde(default)]
    #[serde(rename = "singers")]
    pub singers: String,
    #[serde(default)]
    #[serde(rename = "song_pids")]
    pub song_pids: String,
    #[serde(default)]
    pub triller_available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Rights {
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    #[serde(rename = "cacheable")]
    pub cacheable: String,
    #[serde(default)]
    #[serde(rename = "delete_cached_object")]
    pub delete_cached_object: String,
    #[serde(default)]
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ArtistMap {
    #[serde(default)]
    #[serde(rename = "primary_artists")]
    pub primary_artists: Vec<Artist>,
    #[serde(default)]
    #[serde(rename = "featured_artists")]
    pub featured_artists: Vec<Artist>,
    #[serde(default)]
    pub artists: Vec<Artist>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Artist {
    pub id: String,
    pub name: String,
    #[serde(rename = "role")]
    pub role: String,
    #[serde(rename = "perma_url")]
    pub perma_url: String,
    pub image: String,
    #[serde(rename = "type")]
    pub artist_type: String,
}

/// Search results wrapper
#[derive(Debug, Clone, Deserialize)]
pub struct SearchResults {
    pub albums: Option<SearchData>,
    pub songs: Option<SearchData>,
    pub playlists: Option<SearchData>,
    pub artists: Option<SearchData>,
    pub topquery: Option<SearchData>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SearchData {
    pub data: Vec<serde_json::Value>,
}

/// Trending results
#[derive(Debug, Clone, Deserialize)]
pub struct TrendingResults {
    #[serde(rename = "new_trending")]
    pub new_trending: Vec<Song>,
    #[serde(rename = "new_albums")]
    pub new_albums: Vec<Song>,
    #[serde(rename = "top_playlists")]
    pub top_playlists: Vec<Song>,
    #[serde(rename = "top_albums")]
    pub top_albums: Vec<Song>,
}

impl JioSaavnClient {
    /// Create a new JioSaavn API client
    pub fn new() -> Self {
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
            .build()
            .expect("Failed to create HTTP client");

        // Create cache with 1 hour TTL and max 1000 entries
        let cache = Arc::new(
            Cache::builder()
                .time_to_live(std::time::Duration::from_secs(3600))
                .max_capacity(1000)
                .build()
        );

        Self { client, cache }
    }

    /// Search for songs by query
    pub async fn search(&self, query: &str, limit: usize) -> Result<Vec<Song>, BotError> {
        let cache_key = format!("search:{}:{}", query, limit);
        
        // Check cache first
        if let Some(cached) = self.cache.get(&cache_key).await {
            debug!("Cache hit for search: {}", query);
            return Ok(cached);
        }

        let encoded_query = urlencoding::encode(query);
        let url = format!("{}{}", JIOSAAVN_SEARCH, encoded_query);
        
        info!("Searching JioSaavn for: {}", query);
        
        let response = self.client
            .get(&url)
            .send()
            .await?;

        let text = response.text().await?;
        
        // Parse the JSON response
        let results: SearchResults = serde_json::from_str(&text)
            .map_err(|e| BotError::Serialization(e))?;

        let mut songs = Vec::new();
        
        // Extract songs from results
        if let Some(songs_data) = results.songs {
            for song_json in songs_data.data.into_iter().take(limit) {
                if let Ok(song) = serde_json::from_value::<Song>(song_json) {
                    songs.push(song);
                }
            }
        }
        
        // Also check topquery for direct song matches
        if let Some(topquery) = results.topquery {
            for song_json in topquery.data.into_iter().take(limit - songs.len()) {
                if let Ok(song) = serde_json::from_value::<Song>(song_json) {
                    if !songs.iter().any(|s| s.id == song.id) {
                        songs.push(song);
                    }
                }
            }
        }

        // Decrypt media URLs for all songs
        for song in &mut songs {
            if let Some(url) = Self::decrypt_url(&song.more_info.encrypted_media_url) {
                song.media_url = Some(url);
            }
            song.duration = Some(song.more_info.duration.clone());
            song.artist = Some(song.more_info.singers.clone());
            song.album = Some(song.more_info.album.clone());
        }

        // Cache results
        self.cache.insert(cache_key, songs.clone()).await;
        
        info!("Found {} songs for query: {}", songs.len(), query);
        Ok(songs)
    }

    /// Get song details by ID
    pub async fn get_song_by_id(&self, song_id: &str) -> Result<Option<Song>, BotError> {
        let cache_key = format!("song:{}", song_id);
        
        // Check cache
        if let Some(cached) = self.cache.get(&cache_key).await {
            return Ok(cached.into_iter().next());
        }

        let url = format!("{}{}", JIOSAAVN_SONG_DETAILS, song_id);
        
        let response = self.client
            .get(&url)
            .send()
            .await?;

        let text = response.text().await?;
        
        // Response is a map of song_id -> Song
        let result: std::collections::HashMap<String, Song> = serde_json::from_str(&text)
            .map_err(|e| BotError::Serialization(e))?;

        let mut song = result.into_values().next();
        
        if let Some(ref mut s) = song {
            if let Some(url) = Self::decrypt_url(&s.more_info.encrypted_media_url) {
                s.media_url = Some(url);
            }
            s.duration = Some(s.more_info.duration.clone());
            s.artist = Some(s.more_info.singers.clone());
            s.album = Some(s.more_info.album.clone());
            
            self.cache.insert(cache_key, vec![s.clone()]).await;
        }

        Ok(song)
    }

    /// Get trending songs
    pub async fn get_trending(&self, song_type: &str) -> Result<Vec<Song>, BotError> {
        let cache_key = format!("trending:{}", song_type);
        
        if let Some(cached) = self.cache.get(&cache_key).await {
            return Ok(cached);
        }

        let url = format!("{}{}", JIOSAAVN_TRENDING, song_type);
        
        let response = self.client
            .get(&url)
            .send()
            .await?;

        let text = response.text().await?;
        let result: TrendingResults = serde_json::from_str(&text)
            .map_err(|e| BotError::Serialization(e))?;

        let mut songs = result.new_trending;
        
        // Decrypt URLs
        for song in &mut songs {
            if let Some(url) = Self::decrypt_url(&song.more_info.encrypted_media_url) {
                song.media_url = Some(url);
            }
            song.duration = Some(song.more_info.duration.clone());
            song.artist = Some(song.more_info.singers.clone());
            song.album = Some(song.more_info.album.clone());
        }

        self.cache.insert(cache_key, songs.clone()).await;
        Ok(songs)
    }

    /// Get lyrics for a song
    pub async fn get_lyrics(&self, lyrics_id: &str) -> Result<String, BotError> {
        let url = format!("{}{}", JIOSAAVN_LYRICS, lyrics_id);
        
        let response = self.client
            .get(&url)
            .send()
            .await?;

        let text = response.text().await?;
        let result: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| BotError::Serialization(e))?;

        Ok(result["lyrics"].as_str().unwrap_or("Lyrics not available").to_string())
    }

    /// Get album details and songs
    pub async fn get_album(&self, album_id: &str) -> Result<Vec<Song>, BotError> {
        let url = format!("{}{}", JIOSAAVN_ALBUM_DETAILS, album_id);
        
        let response = self.client
            .get(&url)
            .send()
            .await?;

        let text = response.text().await?;
        let result: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| BotError::Serialization(e))?;

        let mut songs = Vec::new();
        
        if let Some(songs_data) = result["songs"].as_array() {
            for song_json in songs_data {
                if let Ok(mut song) = serde_json::from_value::<Song>(song_json.clone()) {
                    if let Some(url) = Self::decrypt_url(&song.more_info.encrypted_media_url) {
                        song.media_url = Some(url);
                    }
                    song.duration = Some(song.more_info.duration.clone());
                    song.artist = Some(song.more_info.singers.clone());
                    songs.push(song);
                }
            }
        }

        Ok(songs)
    }

    /// Get playlist details and songs
    pub async fn get_playlist(&self, list_id: &str) -> Result<Vec<Song>, BotError> {
        let url = format!("{}{}", JIOSAAVN_PLAYLIST_DETAILS, list_id);
        
        let response = self.client
            .get(&url)
            .send()
            .await?;

        let text = response.text().await?;
        let result: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| BotError::Serialization(e))?;

        let mut songs = Vec::new();
        
        if let Some(songs_data) = result["songs"].as_array() {
            for song_json in songs_data {
                if let Ok(mut song) = serde_json::from_value::<Song>(song_json.clone()) {
                    if let Some(url) = Self::decrypt_url(&song.more_info.encrypted_media_url) {
                        song.media_url = Some(url);
                    }
                    song.duration = Some(song.more_info.duration.clone());
                    song.artist = Some(song.more_info.singers.clone());
                    songs.push(song);
                }
            }
        }

        Ok(songs)
    }

    /// Decrypt JioSaavn encrypted media URL
    /// This is a public algorithm, no authentication needed
    fn decrypt_url(encrypted_url: &str) -> Option<String> {
        if encrypted_url.is_empty() {
            return None;
        }

        let _encrypted = encrypted_url;
        
        // The decryption follows a known pattern
        // First try to generate direct URL from the encrypted string
        let decrypted = Self::try_decrypt(encrypted_url);
        
        if decrypted.is_some() {
            return decrypted;
        }
        
        // Fallback: try to construct URL from song ID patterns
        None
    }

    fn try_decrypt(encrypted: &str) -> Option<String> {
        // JioSaavn URL decryption - reverse engineered public method
        let mut result = String::new();
        let encrypted = encrypted.replace('_', "/").replace('-', "+");
        
        // Try base64 decode
        if let Ok(decoded) = general_purpose::STANDARD.decode(&encrypted) {
            let key = b"38346591";
            for (i, byte) in decoded.iter().enumerate() {
                result.push((*byte ^ key[i % key.len()]) as char);
            }
            
            if result.starts_with("http") {
                // Replace http with https for better compatibility
                return Some(result.replace("http://", "https://"));
            }
        }
        
        None
    }

    /// Format duration from seconds to mm:ss
    pub fn format_duration(seconds: &str) -> String {
        if let Ok(secs) = seconds.parse::<u64>() {
            let mins = secs / 60;
            let rem_secs = secs % 60;
            format!("{:02}:{:02}", mins, rem_secs)
        } else {
            "00:00".to_string()
        }
    }

    /// Format large numbers (play counts)
    pub fn format_count(count: &str) -> String {
        if let Ok(num) = count.parse::<u64>() {
            match num {
                0..=999 => num.to_string(),
                1000..=999_999 => format!("{:.1}K", num as f64 / 1000.0),
                1_000_000..=999_999_999 => format!("{:.1}M", num as f64 / 1_000_000.0),
                _ => format!("{:.1}B", num as f64 / 1_000_000_000.0),
            }
        } else {
            count.to_string()
        }
    }
}

use base64::{Engine as _, engine::general_purpose};
