[!WARNING]
> This TODO list is generated using AI, the rest of the code is not!

# TODO

## P0 — Correctness and stability

- [ ] Implement `Format::can_pass` and `Formats::can_pass`.
- [ ] Complete the remaining `todo!()` methods in `FileSource` and `Playlist`.
- [ ] Replace `unwrap()` calls in request handlers, configuration loading, directory scanning, and metadata parsing with proper error handling.
- [ ] Fix playlist lookup so it does not use `binary_search_by` on an unsorted vector.
- [ ] Handle missing playlists, tracks, empty playlists, and invalid UUIDs consistently.
- [ ] Return structured JSON errors with appropriate HTTP status codes.
- [ ] Remove debug `println!` calls and add structured logging.
- [ ] Make the configured config path and media path configurable at startup instead of hardcoding `./config.example.toml`.

## P1 — Audio serving

- [ ] Determine and return the correct audio MIME type from the file format.
- [ ] Add HTTP byte-range support for seeking and resumable playback.
- [ ] Return `Content-Length`, `Accept-Ranges`, `ETag`, and `Last-Modified` headers where appropriate.
- [ ] Support conditional requests and cache validation.
- [ ] Stream files safely without exposing arbitrary filesystem paths.
- [ ] Add optional audio transcoding for formats unsupported by clients.

## P1 — Metadata and library scanning

- [ ] Read album, album artist, track number, disc number, year, bitrate, sample rate, and codec metadata.
- [ ] Serve embedded cover art through the existing `cover` route.
- [ ] Add an endpoint to rescan the media directory without restarting the server.
- [ ] Watch the media directory for added, removed, and modified files.
- [ ] Preserve stable track IDs across rescans instead of generating new IDs every time.
- [ ] Handle unreadable, unsupported, and malformed media files without aborting the scan.
- [ ] Respect `allowed_formats` case-insensitively and document supported formats.

## P1 — Playlist management

- [ ] Create, rename, and delete playlists.
- [ ] Add and remove tracks from playlists.
- [ ] Reorder tracks within a playlist.
- [ ] Save playlist changes atomically to disk.
- [ ] Implement playlist sorting and shuffle behavior.
- [ ] Add queue operations: enqueue, play next, remove, and clear.
- [ ] Migrate or remove deprecated `sort` and `repeat` fields.

## P2 — Playback state

- [ ] Add endpoints for the current track, next track, and previous track.
- [ ] Add shared play/pause state and playback position.
- [ ] Add repeat and shuffle controls.
- [ ] Persist playback state across restarts.
- [ ] Use shared mutable application state so all clients observe the same playback state.
- [ ] Define behavior when the current track is removed or becomes unavailable.

## P2 — Search and browsing

- [ ] Search titles, artists, albums, genres, and filenames.
- [ ] Add pagination and result limits.
- [ ] Add filters for artist, album, genre, format, and duration.
- [ ] Add artist and album browsing endpoints.
- [ ] Add sorting options to playlist and search responses.

## P2 — API quality

- [ ] Return typed Axum JSON responses instead of manually serializing JSON strings.
- [ ] Add consistent response schemas for playlists, tracks, search results, and errors.
- [ ] Add OpenAPI documentation.
- [X] Add API versioning, for example `/api/v1`.
- [ ] Add CORS configuration.
- [ ] Add health and readiness endpoints.

## P3 — Security and operations

- [ ] Add optional API-key or token authentication.
- [ ] Add rate limiting and request limits.
- [ ] Validate and canonicalize configured filesystem paths.
- [ ] Add environment-variable configuration overrides.
- [ ] Add graceful shutdown.
- [ ] Add metrics for requests, scan results, errors, and active streams.
- [ ] Provide a systemd service or container deployment example.

## P3 — Testing

- [ ] Add unit tests for format filtering, metadata parsing, searching, sorting, and repeat behavior.
- [ ] Add integration tests for every HTTP endpoint.
- [ ] Test range requests, cache headers, malformed UUIDs, missing files, and empty playlists.
- [ ] Test rescanning and playlist persistence.
- [ ] Add a CI workflow running formatting, clippy, and tests.

