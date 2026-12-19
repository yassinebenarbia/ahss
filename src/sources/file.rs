use uuid::Uuid;

use crate::{Config, Music, Playlist, Playlists, music_interface::MusiInterface};

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct FileSource {
    pub playing_music_index: usize,
    pub playing_music_id: Option<Uuid>,
    pub playing_playlist_id: Uuid,
    pub playlists: Playlists,
}

impl FileSource {
    pub fn from_config(config: &Config) -> anyhow::Result<Self> {
        let mut playlists = Playlists::visit_dirs(&config.media_path, &config.allowed_formats);
        playlists.save(&config.playlist_path)?;
        playlists.generate_artworks()?;
        // let playlists = match Playlists::from_path(&config.playlist_path) {
        //     Ok(playlists) => playlists,
        //     Err(_) => Playlists::visit_dirs(&config.media_path, &config.allowed_formats),
        // };

        // this makes zero sense
        Ok(Self {
            playing_playlist_id: playlists.get_default_playlist_id(),
            playing_music_index: 0,
            playing_music_id: None,
            playlists,
        })
    }
}

impl MusiInterface for FileSource {
    async fn get_music(&self, id: Uuid) -> Option<Music> {
        return match self.playlists.get_playlist(&self.playing_playlist_id) {
            Some(playlist) => playlist.get_music(&id),
            None => None,
        };
    }

    async fn get_playlig_playlist(&self) -> Playlist {
        self.playlists.get(&self.playing_playlist_id).unwrap()
    }

    async fn get_playlist(&self, id: uuid::Uuid) -> Option<Playlist> {
        self.playlists
            .playlilsts
            .iter()
            .for_each(|v| println!("{}", v.id));

        let index = self
            .playlists
            .playlilsts
            .binary_search_by(|x| x.id.cmp(&id))
            .ok();
        println!("PLAYLIST INDEX: {:?}", index);

        match index {
            Some(i) => self.playlists.playlilsts.get(i).map(|v| v.to_owned()),
            None => None,
        }
    }

    async fn get_playlists(&self) -> crate::Playlists {
        self.playlists.clone()
    }

    async fn get_playing_music_index(&self) -> usize {
        self.playing_music_index
    }

    async fn get_playing_music_metadata(&self) -> crate::MusicMetadata {
        todo!()
    }

    // wee need to acces the playlist playing music
    async fn get_playing_music_id(&self) -> Option<uuid::Uuid> {
        return match self.playlists.get(&self.playing_playlist_id) {
            Some(playlist) => playlist.get_id(self.playing_music_index),
            None => None,
        };
    }

    async fn get_next_music_index(&self) -> Option<usize> {
        // FIXME: unwrap
        let playlist = self
            .playlists
            .get_playlist(&self.playing_playlist_id)
            .unwrap();
        return playlist.get_next_music_index(self.playing_music_index);
    }

    async fn get_next_music_metadata(&self) -> Option<crate::MusicMetadata> {
        todo!()
    }

    async fn get_next_music_id(&self) -> Option<Uuid> {
        todo!()
    }

    async fn get_previous_music_index(&self) -> Option<usize> {
        todo!()
    }

    async fn get_previous_music_metadata(&self) -> Option<crate::MusicMetadata> {
        todo!()
    }

    async fn get_previous_music_id(&self) -> Option<Uuid> {
        todo!()
    }

    async fn get_music_index(&self, id: Uuid) -> Option<usize> {
        todo!()
    }

    async fn get_music_metadata(&self, id: Uuid) -> Option<crate::MusicMetadata> {
        todo!()
    }

    async fn get_music_id(&self, id: Uuid) -> Option<Uuid> {
        todo!()
    }

    async fn get_playing_music(&self) -> Option<Music> {
        return match self.playlists.get_playlist(&self.playing_playlist_id) {
            Some(s) => match self.playing_music_id {
                Some(id) => s.get_music(&id),
                None => None,
            },
            None => None,
        };
    }

    async fn search_for_music(&self, query: String) -> Vec<crate::Music> {
        todo!()
    }

    async fn search_for_playlist(&self, query: String) -> Vec<String> {
        todo!()
    }
}
