use std::{os::unix::ffi::OsStrExt, path::PathBuf};

use lofty::{
    config::{ParseOptions, ParsingMode},
    file::TaggedFileExt,
    picture::PictureType,
    probe::Probe,
};
use uuid::Uuid;

use crate::Music;

pub struct Store {}

impl Store {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn search_artwork(
        &self,
        store_path: &PathBuf,
        id: &Uuid,
    ) -> anyhow::Result<Option<Vec<u8>>> {
        if !store_path.is_dir() {
            return Err(anyhow::anyhow!("Store path {:?} is uncorrect", store_path));
        }

        // get file name
        // check the hash if it matches the id
        let mut iter = tokio::fs::read_dir(store_path).await?;

        while let Some(entry) = iter.next_entry().await? {
            let file_name = entry.file_name();
            if file_name.as_bytes().eq(id.to_string().as_bytes()) {
                return Ok(Some(tokio::fs::read(&entry.path()).await?));
            }
        }

        return Ok(None);
    }

    pub fn search_artwork_path(
        &self,
        store_path: &PathBuf,
        id: &Uuid,
    ) -> anyhow::Result<Option<String>> {
        if !store_path.is_dir() {
            return Err(anyhow::anyhow!("Store path {:?} is uncorrect", store_path));
        }

        // get file name
        // check the hash if it matches the id
        for p in std::fs::read_dir(store_path)? {
            let entry = p?;
            let file_name = entry.file_name();
            if file_name.as_bytes().eq(id.as_bytes()) {
                return Ok(Some(entry.path().into_string().unwrap()));
            }
        }
        return Ok(None);
    }

    pub fn artwork(&self, path: &PathBuf) -> anyhow::Result<Option<Vec<u8>>> {
        let options = ParseOptions::new()
            .parsing_mode(ParsingMode::Relaxed) // tolerate slightly broken tags
            .read_properties(false); // we only need tags here

        let file = match Probe::open(path)?
            .guess_file_type()?
            .options(options)
            .read()
        {
            Ok(file) => file,
            Err(error) => {
                println!("cannot read tags, skipping artwork, {}", path.display());
                return Ok(None);
            }
        };

        let pictures: Vec<_> = file
            .tags()
            .iter()
            .flat_map(|tag| tag.pictures())
            .filter(|p| !p.data().is_empty())
            .collect();

        Ok(pictures
            .iter()
            .find(|p| p.pic_type() == PictureType::CoverFront)
            .or(pictures.first())
            .map(|p| p.data().to_vec()))
    }

    pub fn generate_and_store_artwork(
        &self,
        store_path: &PathBuf,
        music: &Music,
    ) -> anyhow::Result<Option<String>> {
        let Some(bits) = self.artwork(&music.path)? else {
            return Ok(None);
        };

        std::fs::create_dir_all(store_path)?;

        let stem = music.id.to_string();

        let artwork_path = store_path.join(format!("{stem}"));

        std::fs::write(&artwork_path, bits)?;

        Ok(Some(artwork_path.to_string_lossy().into_owned()))
    }

    pub fn search_or_generate_artwork(
        &self,
        store_path: &PathBuf,
        music: &Music,
    ) -> anyhow::Result<Option<String>> {
        Ok(self
            .search_artwork_path(store_path, &music.id)
            .unwrap_or(self.generate_and_store_artwork(store_path, music)?))
    }
}
