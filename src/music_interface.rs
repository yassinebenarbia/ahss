use std::path::PathBuf;

use uuid::Uuid;

use crate::{Music, MusicMetadata, Playlist, Playlists};

// Every interface want to "serve a playlist" must implement this interface
//
// This interface exist because I'm still not sure yet if I wanna use a .json file
// to keep track of the constructed playlists, or a simple sql db like mysql or sqlite
//
// This interface specifies how other parts of the program will interract with those playlists
// metadata
pub trait MusiInterface {
    async fn get_music(&self, id: Uuid) -> Option<Music>;
    async fn get_playlist(&self, id: Uuid) -> Option<Playlist>;
    async fn get_playlig_playlist(&self) -> Playlist;
    async fn get_playlists(&self) -> Playlists;

    async fn get_playing_music_index(&self) -> usize;
    async fn get_playing_music_metadata(&self) -> MusicMetadata;
    async fn get_playing_music_id(&self) -> Option<Uuid>;

    async fn get_next_music_index(&self) -> Option<usize>;
    async fn get_next_music_metadata(&self) -> Option<MusicMetadata>;
    async fn get_next_music_id(&self) -> Option<Uuid>;

    async fn get_previous_music_index(&self) -> Option<usize>;
    async fn get_previous_music_metadata(&self) -> Option<MusicMetadata>;
    async fn get_previous_music_id(&self) -> Option<Uuid>;

    async fn get_music_index(&self, id: Uuid) -> Option<usize>;
    async fn get_music_metadata(&self, id: Uuid) -> Option<MusicMetadata>;
    async fn get_music_id(&self, id: Uuid) -> Option<Uuid>;

    async fn get_playing_music(&self) -> Option<Music>;
    async fn search_for_music(&self, query: String) -> Vec<Music>;

    // NOTE: gives playlist name/metadata?
    async fn search_for_playlist(&self, query: String) -> Vec<String>;
}
