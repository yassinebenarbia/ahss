Music Server over Http

# Config
```toml
port = 4000
remote = "0.0.0.0"
playlist_path = "./playlist.example.json"
media_path = "./tracks/"
allowed_formats = ["any"] # MP3, MKV, OGG

```

# Endpoints
`/api/v1/playlists`: gives all available playlists 
`/api/v1/playlist/{playlist_id}`: gives the playlist with the id `playlist_id`
`/api/v1/track/{playlist_id}/{track_id}/metadata`: gives the metadata of a give track
`/api/v1/track/{playlist_id}/{track_id}/audio`: gives a stream of the audio file
`/api/v1/search/{playlist_id}?q={query}`: Searches for a track with a similar name to `query` in the playlist with the id `playlist_id`

# Response Structures
## Playlists
```json
Wed 2026-10-28 11:15:56 CET
{
  "playlists": [playlist 1, playlist 2, ...]
}
```
## Playlist
```json
{
  "id": "d54e0e1c-f71c-4886-b462-7d73a50ce3bf",
  "name": "",
  "musics": [first track metadata, second track metadata, ...]
  "sort": "ByTitleAscending",
  "repeat": "AllMusics",
  "playing_index": 0
}
```
## Track metadata
```json
{
    "path": "./tracks/5s_audio.mp3",
    "id": "47990dd2-bc13-4508-9811-86f6a5b27749",
    "url": "/tracks/d54e0e1c-f71c-4886-b462-7d73a50ce3bf/47990dd2-bc13-4508-9811
-86f6a5b27749",
    "title": "unknown",
    "length": {
      "secs": 5,
      "nanos": 42000000
    },
    "artist": "unkown",
    "genre": "unkown"
}
```

# Endpoints
`/playlists`: gives all available playlists 
`/playlist/{playlist_id}`: gives the playlist with the id `playlist_id`
`/track/{playlist_id}/{track_id}/metadata`: gives the metadata of a give track
`/track/{playlist_id}/{track_id}/audio`: gives a stream of the audio file
`/search/{playlist_id}?q={query}`: Searches for a track with a similar name to `query` in the playlist with the id `playlist_id`
