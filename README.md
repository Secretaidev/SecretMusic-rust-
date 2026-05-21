<div align="center">

# 🎵 𝓢𝓮𝓬𝓻𝓮𝓽𝓜𝓾𝓼𝓲𝓬𝓑𝓸𝓽 🎵

<p align="center">
  <img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/MongoDB-4EA94B?style=for-the-badge&logo=mongodb&logoColor=white" alt="MongoDB">
  <img src="https://img.shields.io/badge/Telegram-2CA5E0?style=for-the-badge&logo=telegram&logoColor=white" alt="Telegram">
  <img src="https://img.shields.io/badge/JioSaavn-2BB540?style=for-the-badge&logo=music&logoColor=white" alt="JioSaavn">
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Version-1.0.0-blue?style=flat-square" alt="Version">
  <img src="https://img.shields.io/badge/License-MIT-green?style=flat-square" alt="License">
  <img src="https://img.shields.io/badge/Status-Production-ready-success?style=flat-square" alt="Status">
  <img src="https://img.shields.io/badge/Platform-Render%20%7C%20Railway-orange?style=flat-square" alt="Platform">
</p>

**The most advanced, premium Telegram voice chat music bot powered by JioSaavn API**

<p align="center">
  <b>🚀 Zero cookies • 🎯 Button-based • ⚡ Ultra-fast • 💎 Premium UI</b>
</p>

---

</div>

## ✨ Features

| Feature | Description | Icon |
|---------|-------------|------|
| 🎵 **Voice Chat Playback** | Stream high-quality music directly in Telegram voice chats | `Premium` |
| 🔍 **Smart Search** | Find any song, album, or artist instantly via JioSaavn | `Instant` |
| 📋 **Queue Management** | Add, remove, shuffle, and manage your playlist | `Advanced` |
| 🔥 **Trending** | Discover trending and new release music | `Real-time` |
| 📜 **Lyrics** | View song lyrics directly in chat | `Synced` |
| ❤️ **Favorites** | Save your favorite songs to personal playlist | `Persistent` |
| 📊 **Statistics** | Track plays, active chats, and user stats | `Detailed` |
| 🎨 **Premium UI** | Beautiful buttons with stylish Unicode fonts | `Unique` |
| ⚡ **Low Resource** | Optimized for minimal server load and memory usage | `Efficient` |
| 🔒 **Owner Controls** | Admin panel with broadcast and management tools | `Secure` |

## 🛠️ Tech Stack

```
┌─────────────────────────────────────────┐
│         SecretMusicBot Stack            │
├─────────────────────────────────────────┤
│  Language    │  Rust 🦀                 │
│  Framework   │  Grammers (MTProto)      │
│  Database    │  MongoDB 🍃              │
│  Music API   │  JioSaavn (No Cookies)   │
│  Cache       │  Moka (In-Memory)        │
│  Runtime     │  Tokio (Async)           │
│  Deploy      │  Render / Railway        │
└─────────────────────────────────────────┘
```

## 🚀 Quick Deploy

### Deploy to Render

[![Deploy to Render](https://render.com/images/deploy-to-render-button.svg)](https://render.com/deploy)

1. Click the button above
2. Add your environment variables
3. Deploy instantly!

### Deploy to Railway

[![Deploy on Railway](https://railway.app/button.svg)](https://railway.app/template)

1. Click the button above
2. Connect your repository
3. Add environment variables
4. Deploy!

### Manual Deploy

```bash
# Clone the repository
git clone https://github.com/itsmesecret/SecretMusicBot.git
cd SecretMusicBot

# Copy and fill environment variables
cp .env.example .env
nano .env

# Build with Docker
docker build -t secret-music-bot .
docker run -d --env-file .env --name musicbot secret-music-bot
```

## ⚙️ Configuration

Create a `.env` file with the following variables:

```env
# ═══════════════════════════════════════════
#  REQUIRED CONFIGURATION
# ═══════════════════════════════════════════

# Telegram API credentials (get from my.telegram.org)
API_ID=your_api_id
API_HASH=your_api_hash

# Bot authentication (choose one)
BOT_TOKEN=your_bot_token          # OR
STRING_SESSION=your_string_session

# MongoDB connection
MONGODB_URI=mongodb+srv://user:pass@cluster.mongodb.net/secret_music_bot

# ═══════════════════════════════════════════
#  OPTIONAL CONFIGURATION
# ═══════════════════════════════════════════

# Bot info
BOT_USERNAME=SecretMusicBot
OWNER_ID=8787161568
OWNER_USERNAME=its_me_secret

# Channels & Groups
LOGS_CHANNEL_ID=-1001234567890
SUPPORT_GROUP=OliviaSupportChat
SUPPORT_CHANNEL=OliviaBots

# Performance tuning
MAX_QUEUE_SIZE=200
DOWNLOAD_WORKERS=4
CACHE_TTL_SECONDS=3600
MAX_SONG_DURATION_MINUTES=15
```

## 📋 Commands Reference

### Music Commands
| Command | Description | Example |
|---------|-------------|---------|
| `/play` | Play a song | `/play Tum Hi Ho` |
| `/search` | Search for songs | `/search Arijit Singh` |
| `/skip` | Skip current song | `/skip` |
| `/pause` | Pause playback | `/pause` |
| `/resume` | Resume playback | `/resume` |
| `/stop` | Stop and clear queue | `/stop` |
| `/queue` | Show current queue | `/queue` |
| `/volume` | Set volume (0-200) | `/volume 100` |
| `/shuffle` | Shuffle the queue | `/shuffle` |
| `/lyrics` | Get song lyrics | `/lyrics Perfect` |

### General Commands
| Command | Description |
|---------|-------------|
| `/start` | Show welcome menu |
| `/help` | Show help message |
| `/stats` | Show bot statistics |
| `/settings` | Bot settings |
| `/trending` | Show trending music |
| `/admin` | Owner admin panel |

## 🎨 Premium UI Preview

```
╔══════════════════════════════════════╗
║     🎵  𝓢𝓮𝓬𝓻𝓮𝓽𝓜𝓾𝓼𝓲𝓬𝓑𝓸𝓽  🎵          ║
║                                      ║
║     ▶️  Now Playing                  ║
║     🎵 Tum Hi Ho                     ║
║     👤 Arijit Singh                  ║
║     💿 Aashiqui 2                    ║
║     🕐 04:22                         ║
║                                      ║
║  ⏮️  ⏸️  ⏭️  🔀  🔁  📋              ║
║  🔉  🔊  🔇  ❤️  📜  ⏹️               ║
╚══════════════════════════════════════╝
```

## 🔧 Advanced Configuration

### Button Color System

| Color | Action Type | Buttons |
|-------|-------------|---------|
| 🟢 Green | Positive | Play, Add, Confirm, Resume |
| 🔴 Red | Negative | Stop, Remove, Delete, Mute |
| 🔵 Blue | Navigation | Next, Back, Pages, Search |
| 🟡 Yellow | Info | Stats, Help, Settings |
| 🟠 Orange | Media | Pause, Volume, Shuffle |
| 🟣 Purple | Special | Repeat, Lyrics, Favorites |

### Memory Optimization

The bot is designed for minimal resource usage:
- **Queue**: Fixed capacity with O(1) operations
- **Cache**: Moka in-memory cache with TTL
- **Connections**: MongoDB connection pooling (min: 2, max: 10)
- **Release build**: LTO + strip + panic=abort

## 📞 Support

<p align="center">
  <a href="https://t.me/OliviaSupportChat">
    <img src="https://img.shields.io/badge/Support%20Group-@OliviaSupportChat-2CA5E0?style=for-the-badge&logo=telegram&logoColor=white" alt="Support Group">
  </a>
  <a href="https://t.me/OliviaBots">
    <img src="https://img.shields.io/badge/Channel-@OliviaBots-2CA5E0?style=for-the-badge&logo=telegram&logoColor=white" alt="Channel">
  </a>
</p>

<p align="center">
  <b>👤 Owner:</b> <a href="https://t.me/its_me_secret">@its_me_secret</a>
</p>

## 📝 License

This project is licensed under the MIT License - see below:

```
MIT License

Copyright (c) 2024 SecretMusicBot (@its_me_secret)

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
```

## 🙏 Credits

- [Grammers](https://github.com/Lonami/grammers) - Telegram MTProto client
- [JioSaavn API](https://www.jiosaavn.com) - Music streaming service
- [Rust](https://www.rust-lang.org/) - Programming language
- [MongoDB](https://www.mongodb.com/) - Database

---

<div align="center">

**Made with ❤️ by [@its_me_secret](https://t.me/its_me_secret)**

**SecretMusicBot** | [Support](https://t.me/OliviaSupportChat) | [Channel](https://t.me/OliviaBots)

</div>
