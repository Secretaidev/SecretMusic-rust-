//! Music Queue Management
//! 
//! Thread-safe queue with O(1) operations and minimal memory footprint.

use std::collections::VecDeque;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::jiosaavn::Song;

/// Thread-safe song queue
pub struct SongQueue {
    inner: Arc<RwLock<QueueInner>>,
    max_size: usize,
}

struct QueueInner {
    /// Main song queue
    queue: VecDeque<Song>,
    /// Current position in queue
    position: usize,
    /// Previously played songs (for back navigation)
    history: Vec<Song>,
}

impl SongQueue {
    /// Create a new queue with specified max size
    pub fn new(max_size: usize) -> Self {
        Self {
            inner: Arc::new(RwLock::new(QueueInner {
                queue: VecDeque::with_capacity(max_size),
                position: 0,
                history: Vec::new(),
            })),
            max_size,
        }
    }

    /// Add a song to the end of the queue
    pub async fn push_back(&self, song: Song) -> Result<usize, crate::error::BotError> {
        let mut inner = self.inner.write().await;
        
        if inner.queue.len() >= self.max_size {
            return Err(crate::error::BotError::QueueFull(self.max_size));
        }
        
        inner.queue.push_back(song);
        let position = inner.queue.len();
        
        Ok(position)
    }

    /// Add a song to the front of the queue (play next)
    pub async fn push_front(&self, song: Song) -> Result<(), crate::error::BotError> {
        let mut inner = self.inner.write().await;
        
        if inner.queue.len() >= self.max_size {
            return Err(crate::error::BotError::QueueFull(self.max_size));
        }
        
        // Insert at current position + 1
        let insert_pos = inner.position.saturating_add(1);
        inner.queue.insert(insert_pos, song);
        
        Ok(())
    }

    /// Get the next song to play
    pub async fn next(&self) -> Option<Song> {
        let mut inner = self.inner.write().await;
        
        if inner.position < inner.queue.len() {
            let song = inner.queue.get(inner.position)?.clone();
            
            // Save to history
            if inner.history.len() >= 50 {
                inner.history.remove(0);
            }
            inner.history.push(song.clone());
            
            inner.position += 1;
            Some(song)
        } else {
            None
        }
    }

    /// Get the previous song from history
    pub async fn previous(&self) -> Option<Song> {
        let mut inner = self.inner.write().await;
        
        // Move position back
        if inner.position > 0 {
            inner.position -= 1;
        }
        
        // Return from history if available
        inner.history.pop()
    }

    /// Get current song without advancing
    pub async fn current(&self) -> Option<Song> {
        let inner = self.inner.read().await;
        
        if inner.position > 0 && inner.position <= inner.queue.len() {
            inner.queue.get(inner.position - 1).cloned()
        } else {
            None
        }
    }

    /// Get queue length
    pub async fn len(&self) -> usize {
        let inner = self.inner.read().await;
        inner.queue.len()
    }

    /// Check if queue is empty
    pub async fn is_empty(&self) -> bool {
        self.len().await == 0
    }

    /// Get remaining songs count
    pub async fn remaining(&self) -> usize {
        let inner = self.inner.read().await;
        inner.queue.len().saturating_sub(inner.position)
    }

    /// Get total duration of queue
    pub async fn total_duration(&self) -> u64 {
        let inner = self.inner.read().await;
        inner.queue.iter()
            .filter_map(|s| s.duration.as_ref()?.parse::<u64>().ok())
            .sum()
    }

    /// Get a slice of the queue (for display)
    pub async fn get_slice(&self, start: usize, count: usize) -> Vec<(usize, Song)> {
        let inner = self.inner.read().await;
        
        inner.queue.iter()
            .enumerate()
            .skip(start)
            .take(count)
            .map(|(i, s)| (i + 1, s.clone()))
            .collect()
    }

    /// Remove a song by index (1-based)
    pub async fn remove(&self, index: usize) -> Option<Song> {
        let mut inner = self.inner.write().await;
        
        if index == 0 || index > inner.queue.len() {
            return None;
        }
        
        let song = inner.queue.remove(index - 1);
        
        // Adjust position if needed
        if inner.position >= index && inner.position > 0 {
            inner.position -= 1;
        }
        
        song
    }

    /// Clear the entire queue
    pub async fn clear(&self) {
        let mut inner = self.inner.write().await;
        inner.queue.clear();
        inner.position = 0;
        inner.history.clear();
    }

    /// Shuffle the queue (keeping current song)
    pub async fn shuffle(&self) {
        use rand::seq::SliceRandom;
        use rand::thread_rng;
        
        let mut inner = self.inner.write().await;
        
        // Keep songs before position intact, shuffle the rest
        if inner.position < inner.queue.len() {
            let mut to_shuffle: Vec<Song> = inner.queue.drain(inner.position..).collect();
            to_shuffle.shuffle(&mut thread_rng());
            inner.queue.extend(to_shuffle);
        }
    }

    /// Move a song from one position to another
    pub async fn move_song(&self, from: usize, to: usize) -> Result<(), crate::error::BotError> {
        let mut inner = self.inner.write().await;
        
        if from == 0 || from > inner.queue.len() || to == 0 || to > inner.queue.len() {
            return Err(crate::error::BotError::InvalidInput("Invalid position".into()));
        }
        
        if from == to {
            return Ok(());
        }
        
        let song = inner.queue.remove(from - 1)
            .ok_or_else(|| crate::error::BotError::InvalidInput("Song not found".into()))?;
        
        inner.queue.insert(to - 1, song);
        
        Ok(())
    }

    /// Get queue as formatted text list
    pub async fn get_formatted_list(&self, start: usize, count: usize) -> String {
        let inner = self.inner.read().await;
        let mut text = String::new();
        
        for (i, song) in inner.queue.iter().enumerate().skip(start - 1).take(count) {
            let marker = if i + 1 == inner.position {
                "▶️"
            } else {
                "🎵"
            };
            
            let duration = crate::jiosaavn::JioSaavnClient::format_duration(
                song.duration.as_deref().unwrap_or("0")
            );
            
            text.push_str(&format!(
                "{} {}. {} - {} ({}\n",
                marker,
                i + 1,
                song.title,
                song.artist.as_deref().unwrap_or("Unknown"),
                duration
            ));
        }
        
        text
    }
}

impl Clone for SongQueue {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
            max_size: self.max_size,
        }
    }
}
