use crate::Config;

#[test]
fn test_config() {
    let config_txt = r#"
    port = 4000
    remote = "127.0.0.1"
    playlist_path = "~/Programming/Rust/ahss/playlist.example.json"
    media_path = "~/Programming/Rust/ahss/tracks/"
    allowed_formats = ["MP3", "OGG"]
    "#;
    let config: Config = toml::from_str(&config_txt).unwrap();
    println!("{:?}", config);
}
