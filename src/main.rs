mod music_interface;
mod sources;
mod store;
mod tests;

use axum::body::Body;
use axum::http::Response;
use axum::response::IntoResponse;
use lofty::picture::MimeType;
use nucleo_matcher::Matcher;
use nucleo_matcher::pattern::{CaseMatching, Normalization, Pattern};
use reqwest::{StatusCode, header};
use std::borrow::Cow;
use std::collections::HashMap;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::io::BufReader;
use tokio_util::io::ReaderStream;

use axum::extract::State;
use axum::extract::{Path as UrlPathVar, Query};
use axum::routing::get;
use axum::{self, Router};
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::tag::Accessor;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use tokio;
use uuid::Uuid;

use crate::music_interface::MusiInterface;
use crate::sources::file::FileSource;
use crate::store::Store;

// FIXME: make this derived from config
const MUSIC_NS: Uuid = Uuid::from_u128(0x6b1f_0f3e_9c2a_4e1d_8a55_2f7d_3c91_b0aa);

#[derive(Clone, Deserialize, Serialize, Debug)]
enum Format {
    Any,
    MP3,
    MKV,
    OGG,
}

impl Format {
    fn can_pass<T>(&self, format: &T) -> bool
    where
        T: ToString,
    {
        todo!()
    }
}

#[derive(Clone, Deserialize, Serialize, Debug)]
struct Formats(Vec<Format>);

impl Formats {
    fn can_pass<T>(&self, format: &T) -> bool
    where
        T: ToString + Sized,
    {
        todo!()
    }
}

#[derive(Clone, Deserialize, Serialize, Debug)]
pub struct Config {
    port: u16,
    remote: String,
    playlist_path: std::path::PathBuf,
    media_path: std::path::PathBuf,
    allowed_formats: Option<Formats>,
    // thumbnail_store: std::path::PathBuf
}
impl Config {
    fn read_file(path: &PathBuf) -> anyhow::Result<Self> {
        Ok(toml::from_str(&std::fs::read_to_string(&path)?)?)
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            port: 4000,
            remote: format!("0.0.0.0"),
            playlist_path: std::path::PathBuf::from("../tracks/playlist.json"),
            media_path: std::path::PathBuf::from("../tracks/"),
            allowed_formats: None,
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub enum Sort {
    #[default]
    ByTitleAscending,
    ByTitleDescending,
    // TODO: rename to ByNewest or ByNewestAscending
    ByModificationTimeAscending,
    // TODO: rename to ByOldes or ByNewestDescending
    ByModificationTimeDescending,
    ByDurationAscending,
    ByDurationDescending,
    ArtistAscending,
    ArtistDescending,
    Shuffle,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub enum Repeat {
    /// repeat the currently playing music
    SameMusic,
    #[default]
    /// cyclye through all the playlist
    AllMusics,
    /// stop after the currently playing music
    Dont,
}

#[derive(Debug, Clone)]
pub struct ImageType(MimeType);

impl serde::Serialize for ImageType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let c_as_str = format!("{:?}", self.0);
        serializer.serialize_str(&c_as_str)
    }
}

impl<'de> serde::Deserialize<'de> for ImageType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct Visitor;
        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = ImageType;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("Visitor")
            }
            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                if v.contains("Jpeg") {
                    Ok(ImageType(MimeType::Jpeg))
                } else if v.contains("Png") {
                    Ok(ImageType(MimeType::Png))
                } else if v.contains("Tiff") {
                    Ok(ImageType(MimeType::Tiff))
                } else if v.contains("Bmp") {
                    Ok(ImageType(MimeType::Bmp))
                } else if v.contains("Gif") {
                    Ok(ImageType(MimeType::Gif))
                } else {
                    panic!("Unknown field")
                }
            }
        }
        deserializer.deserialize_str(Visitor)
    }
}

impl Default for ImageType {
    fn default() -> Self {
        Self(lofty::picture::MimeType::Jpeg)
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
struct Picture {
    data: Vec<u8>,
    img_type: ImageType,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct MusicMetadata {
    cover: Option<Picture>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct Music {
    pub path: PathBuf,
    pub id: uuid::Uuid,
    pub url: String,
    pub title: String,
    pub length: Duration,
    pub artist: String,
    pub genre: String,
    pub artwork: Option<String>,
}

impl Music {
    pub fn music_id(file: &Path) -> Uuid {
        let rel = file;
        let key = rel.to_string_lossy().replace('\\', "/");
        Uuid::new_v5(&MUSIC_NS, key.as_bytes())
    }

    fn from_path(path: &PathBuf, playlist_id: &Uuid) -> Option<Music> {
        if path.to_str().unwrap_or("").is_empty() {
            return None;
        }

        let res = lofty::probe::Probe::open(PathBuf::from(&path).as_path()).unwrap();
        match res.read() {
            Ok(tags_read) => {
                let ptag_type = tags_read.primary_tag_type();
                let tag = tags_read.tag(ptag_type);
                match tag {
                    Some(tag) => {
                        let title = tag.title().unwrap_or(Cow::from("Unknown"));
                        let genre = tag.genre().unwrap_or(Cow::from("Unknown"));
                        let artist = tag.artist().unwrap_or(Cow::from("Unknown"));
                        let properties = tags_read.properties();
                        let duration = properties.duration();
                        let id = Music::music_id(&path);
                        let url = format!("/tracks/{playlist_id}/{id}");
                        let artwork = None; //FIXME
                        return Some(Self {
                            id,
                            url: url,
                            artwork,
                            title: String::from(title),
                            path: PathBuf::from(path.clone()),
                            length: duration,
                            artist: String::from(artist),
                            genre: String::from(genre),
                        });
                    }
                    None => {
                        let properties = tags_read.properties();
                        let duration = properties.duration();
                        let id = Music::music_id(&path);
                        let url = format!("/tracks/{playlist_id}/{id}");
                        let title = format!("unknown");
                        let genre = format!("unkown");
                        let artist = format!("unkown");
                        let path = PathBuf::from(path.clone());
                        let artwork = None; //FIXME
                        return Some(Self {
                            id,
                            url,
                            title,
                            path,
                            length: duration,
                            artist,
                            genre,
                            artwork,
                        });
                    }
                }
            }
            Err(e) => None,
        }
    }
}

#[allow(dead_code)]
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct Playlist {
    id: Uuid,
    name: String,
    musics: Vec<Music>,
    #[deprecated]
    sort: Sort,
    #[deprecated]
    repeat: Repeat,
    playing_index: u32,
}

impl Playlist {
    pub fn search_music(&self, query: &str) -> Vec<&Music> {
        if query.trim().is_empty() {
            return Vec::new();
        }

        let mut matcher = Matcher::new(nucleo_matcher::Config::DEFAULT);
        let pattern = Pattern::parse(query, CaseMatching::Ignore, Normalization::Smart);

        let mut results: Vec<(u32, &Music)> = self
            .musics
            .iter()
            .filter_map(|music| {
                let mut buffer = Vec::new();
                let haystack = nucleo_matcher::Utf32Str::new(&music.title, &mut buffer);

                pattern
                    .score(haystack, &mut matcher)
                    .map(|score| (score, music))
            })
            .collect();

        results.sort_unstable_by(|a, b| b.0.cmp(&a.0));

        results.into_iter().map(|(_, music)| music).collect()
    }

    fn visit_dirs(path: &PathBuf, allowed_formats: &Option<Formats>) -> Self {
        let mut musics: Vec<Music> = vec![];
        let playlist_id = Uuid::new_v4();

        if path.is_dir() {
            for entry in std::fs::read_dir(path).unwrap() {
                let entry = entry.unwrap();
                let path = entry.path();
                if path.is_dir() {
                    Self::visit_dirs(&path, allowed_formats)
                        .musics
                        .iter()
                        .for_each(|music| {
                            if let Some(music) = Music::from_path(&music.path.clone(), &playlist_id)
                            {
                                musics.push(music);
                            }
                        });
                } else {
                    // FIXME: if let chain
                    // if allowed formats is specified
                    if let Some(extension) = path.extension() {
                        if let Some(formats) = allowed_formats
                            && !formats.can_pass(&extension.to_str().unwrap())
                        {
                            #[cfg(feature = "full-log")]
                            info!("EXCLUDED PATH: {:#?}", path);
                            continue;
                        }

                        if let Some(music) = Music::from_path(&path, &playlist_id) {
                            musics.push(music);
                        }
                    }
                }
            }
        }

        Self {
            id: playlist_id,
            musics,
            playing_index: u32::default(),
            sort: Sort::default(),
            repeat: Repeat::default(),
            name: String::default(),
        }
    }

    fn get_id(&self, playing_music_index: usize) -> Option<Uuid> {
        todo!()
    }

    fn get_music_by_index(&self, music_index: usize) -> Option<Music> {
        self.musics.get(music_index).map(|v| v.to_owned())
    }

    fn get_cover_path(&self, id: &Uuid) -> anyhow::Result<Option<String>> {
        let store_path = PathBuf::new();

        Store::new().search_artwork_path(&store_path, id)
    }

    pub async fn get_cover(&self, id: &Uuid) -> anyhow::Result<Option<Vec<u8>>> {
        let store_path = PathBuf::from(r"/tmp/musics/");

        Store::new().search_artwork(&store_path, id).await
    }

    fn get_music(&self, id: &Uuid) -> Option<Music> {
        self.musics
            .iter()
            .find(|v| v.id.eq(id))
            .map(|v| v.to_owned())
        // let index = self.musics.binary_search_by(|v| v.id.cmp(id)).ok()?;
        // self.musics.get(index).map(|v| v.to_owned())
    }

    fn get_next_music_index(&self, music_index: usize) -> Option<usize> {
        match self.repeat {
            Repeat::SameMusic => Some(music_index),
            Repeat::AllMusics => {
                if music_index == self.musics.len() {
                    return Some(0);
                } else {
                    return Some(music_index + 1);
                }
            }
            Repeat::Dont => None,
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct Playlists {
    playlilsts: Vec<Playlist>,
}

pub fn artwork_for(path: &PathBuf, id: &Music) -> anyhow::Result<Option<String>> {
    Store::new().search_or_generate_artwork(path, id)
}

impl Playlists {
    pub fn generate_artworks(&mut self) -> anyhow::Result<()> {
        let mut seen = HashMap::new();
        let store_path = PathBuf::from("/tmp/musics");

        for music in self.playlilsts.iter_mut().flat_map(|p| p.musics.iter_mut()) {
            if music.artwork.is_none() {
                music.artwork = seen
                    .entry(music.id.clone())
                    .or_insert_with(|| artwork_for(&store_path, &music).unwrap())
                    .clone();
            }
        }
        Ok(())
    }

    pub fn get_default_playlist_id(&self) -> Uuid {
        // anonymous playlist
        self.search_by_name("").unwrap()
    }

    pub fn search_by_name(&self, name: &str) -> Option<Uuid> {
        self.playlilsts
            .iter()
            .find(|playlist| playlist.name.eq_ignore_ascii_case(name))
            .map(|playlist| playlist.id)
    }

    pub fn search_by_id(&self, id: &Uuid) -> Option<Uuid> {
        self.playlilsts
            .iter()
            .find(|playlist| &playlist.id == id)
            .map(|playlist| playlist.id)
    }

    pub fn playlists_len(&self) -> usize {
        self.playlilsts.len()
    }

    pub fn from_path(path: &PathBuf) -> anyhow::Result<Self> {
        Ok(serde_json::from_str(&std::fs::read_to_string(path)?)?)
    }

    pub fn save(&self, path: &PathBuf) -> anyhow::Result<()> {
        std::fs::write(path, serde_json::to_string_pretty(&self)?)?;
        Ok(())
    }

    fn visit_dirs(path: &PathBuf, allowed_formats: &Option<Formats>) -> Self {
        return Self {
            playlilsts: vec![Playlist::visit_dirs(&path, allowed_formats)],
        };
    }

    fn update(config: &Config) -> anyhow::Result<()> {
        let playlists = match Self::from_path(&config.playlist_path) {
            Ok(playlists) => playlists,
            Err(_) => Self::visit_dirs(&config.media_path, &config.allowed_formats),
        };
        // let plalists = Self::visit_dirs(&config.media_path);
        println!("WRITING CONFIG TO {:?}", config.playlist_path);
        playlists.save(&config.playlist_path)?;

        // read media from the directory
        // create a new Playlist
        // save it in path
        Ok(())
    }

    fn get(&self, playing_playlist_id: &Uuid) -> Option<Playlist> {
        self.playlilsts
            .iter()
            .find(|playlist| &playlist.id == playing_playlist_id)
            .cloned()
    }

    /// returns None if playlist id does not exist
    fn get_playlist(&self, playlist_id: &Uuid) -> Option<Playlist> {
        self.playlilsts
            .iter()
            .find(|playlist| &playlist.id == playlist_id)
            .cloned()
    }
}

pub async fn route_specefic_playlist(
    State(source): State<FileSource>,
    UrlPathVar(id): UrlPathVar<Uuid>,
) -> Result<String, StatusCode> {
    let playlist = source.playlists.get(&id).ok_or(StatusCode::NOT_FOUND)?;

    serde_json::to_string_pretty(&playlist).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

#[derive(Debug, Deserialize)]
pub struct SearchQueryParams {
    q: String,
}

pub async fn search_track(
    State(source): State<FileSource>,
    UrlPathVar(playlist_id): UrlPathVar<Uuid>,
    Query(params): Query<SearchQueryParams>,
) -> Result<Response<Body>, StatusCode> {
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/json")
        .body(Body::from(
            serde_json::to_string(
                &source
                    .playlists
                    .get_playlist(&playlist_id)
                    .unwrap()
                    .search_music(&params.q),
            )
            .unwrap(),
        ))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

pub async fn route_playlists(State(source): State<FileSource>) -> String {
    serde_json::to_string_pretty(&source.playlists).unwrap()
}

pub async fn route_playlist(State(source): State<FileSource>) -> String {
    serde_json::to_string_pretty(&source.playlists.get(&source.playing_playlist_id).unwrap())
        .unwrap()
}

pub async fn route_playing_metadata(
    State(source): State<FileSource>,
    UrlPathVar(id): UrlPathVar<Uuid>,
) -> String {
    todo!()
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all(deserialize = "lowercase"))]
pub enum RouteTarget {
    Audio,
    Cover,
    Metadata,
}

pub async fn route_track_target(
    State(source): State<FileSource>,
    UrlPathVar((playlist_id, track_id, target)): UrlPathVar<(Uuid, Uuid, RouteTarget)>,
) -> Result<Response<Body>, StatusCode> {
    return match target {
        RouteTarget::Audio => {
            route_track_audio(State(source), UrlPathVar((playlist_id, track_id))).await
        }
        RouteTarget::Metadata => {
            route_track_metadata(State(source), UrlPathVar((playlist_id, track_id))).await
        }
        RouteTarget::Cover => {
            todo!()
        }
    };
}

fn default_start_counter() -> u32 {
    0
}

#[derive(Deserialize)]
struct CoverRequestParams {
    #[serde(default = "default_start_counter")]
    s: u32,
    e: u32,
}

pub async fn route_playlist_covers(
    State(source): State<FileSource>,
    UrlPathVar((playlist_id, track_id)): UrlPathVar<(Uuid, Uuid)>,
) -> anyhow::Result<Response<Body>, StatusCode> {
    println!("fetching playlist from source... {:?}", playlist_id);
    let playlist = source
        .get_playlist(playlist_id)
        .await
        .ok_or(StatusCode::NOT_FOUND)?;

    println!("fetching cover for... {:?}", track_id);

    let cover = playlist
        .get_cover(&track_id)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?
        .ok_or(StatusCode::NOT_FOUND)?;
    println!("cover found!");
    println!("{:?}", cover.first_chunk::<10>());

    println!("cover found!");
    let chunk = cover.first_chunk::<10>();
    println!("{:?}", chunk);

    const CACHE: &str = "public, max-age=31536000, immutable";
    let etag = format!("\"{playlist_id}-{track_id}\"");
    let cache_headers = [
        (header::CACHE_CONTROL, CACHE.to_owned()),
        (header::ETAG, etag.clone()),
    ];

    let body = Body::from_stream(ReaderStream::new(BufReader::new(Cursor::new(cover))));
    Ok((cache_headers, [(header::CONTENT_TYPE, "image/webp")], body).into_response())
}

pub async fn route_track_metadata(
    State(source): State<FileSource>,
    UrlPathVar((playlist_id, track_id)): UrlPathVar<(Uuid, Uuid)>,
) -> Result<Response<Body>, StatusCode> {
    println!("fetching playlist from source.., {:?}", playlist_id);
    let playlist = source
        .get_playlist(playlist_id)
        .await
        .ok_or(StatusCode::NOT_FOUND)?;

    println!("playlist length: {:?}", playlist.musics.len());

    println!("fetching music from source.. {track_id}");
    let music = playlist.get_music(&track_id).ok_or(StatusCode::NOT_FOUND)?;
    println!("fetch done sucessfully!");

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/json")
        .body(Body::from(serde_json::to_string(&music).unwrap()))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

pub async fn route_track_audio(
    State(source): State<FileSource>,
    UrlPathVar((playlist_id, track_id)): UrlPathVar<(Uuid, Uuid)>,
) -> Result<Response<Body>, StatusCode> {
    println!("fetching playlist from source..");
    let playlist = source
        .get_playlist(playlist_id)
        .await
        .ok_or(StatusCode::NOT_FOUND)?;

    println!("fetching audio from source..");
    let music = playlist.get_music(&track_id).ok_or(StatusCode::NOT_FOUND)?;

    println!("oppening audio file");
    let file = tokio::fs::File::open(music.path)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;

    println!("streaming audio file");
    let stream = ReaderStream::new(file);

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "audio/mpeg")
        .body(Body::from_stream(stream))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let path = PathBuf::from("./config.example.toml");
    let config = Config::read_file(&path)?;
    println!("Config read sucessfully");
    // Playlists::update(&config)?;
    let source = FileSource::from_config(&config)?;

    let app = Router::new()
        // gets a specific music metadata
        .route(
            "/api/v1/tracks/{playlist_id}/{id}/metadata",
            get(route_track_metadata),
        )
        .route(
            "/api/v1/covers/{playlist_id}/{track_id}",
            get(route_playlist_covers),
        )
        .route("/api/v1/", get(|| async { "Hello, World!" }))
        .route("/api/v1/ping", get(|| async { "pong!" }))
        // Gives a specific playlist
        .route("/api/v1/playlist/{id}", get(route_specefic_playlist))
        // Route all playlists
        .route("/api/v1/playlist", get(route_playlist))
        // Routs every playlists
        .route("/api/v1/playlists", get(route_playlists))
        .route("/api/v1/search/{id}", get(search_track))
        .route(
            "/api/v1/tracks/{playlist_id}/{track_id}/{target}",
            get(route_track_target),
        )
        .with_state(source);

    let listener = tokio::net::TcpListener::bind(format!("{}:{}", config.remote, config.port))
        .await
        .unwrap();

    axum::serve(listener, app).await.unwrap();
    Ok(())
}
