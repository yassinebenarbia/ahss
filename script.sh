#!/bin/sh
source /home/tinker/Programming/Rust/ahss/.env
PLAYLIST="${2:-${PLAYLIST:-}}"
TRACK="${3:-${TRACK:-}}"

TOKEN="${TOKEN:-}"

PORT="${PORT:-4000}"

HTTP_URL="http://127.0.0.1:${PORT}"
HTTP_PORT="${HTTP_PORT:-3000}"

TOKEN_PATH=${TOKEN_PATH:-'.data.token.token'}


case $1 in
  pick_playlist)
      PLAYLIST=$(curl "$HTTP_URL/playlists"\
      | jq .playlilsts[0].id)
      export "PLAYLIST=$PLAYLIST"
      echo "PLAYLIST=$PLAYLIST" 
      ;;
  playlists)
      curl "$HTTP_URL/playlists"\
      | jq .
    ;;
  playlist)
    curl "$HTTP_URL/playlist/$PLAYLIST" \
    | jq .
    ;;
  audio)
    URL="$HTTP_URL/tracks/$PLAYLIST/$TRACK/audio"
    echo $URL
    curl "$URL" --output out
    ;;
  *)
    echo "Unkown command"
    echo "commands are [playlists, palylist, audio]"
    ;;
esac
