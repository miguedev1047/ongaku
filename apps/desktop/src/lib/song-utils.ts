import type { TPlaylistSong } from "@/features/playlist-songs/types"

export function getCoverUrl({
  song,
  port = 31047
}: {
  song: TPlaylistSong
  port?: number
}) {
  const url = `http://127.0.0.1:${port}/api/song-cover?path=${encodeURIComponent(song.path)}&id=${encodeURIComponent(song.id)}`
  return url
}

export function getSongUrl({
  song,
  port = 31047,
}: {
  song: TPlaylistSong
  port?: number
}) {
  const url = `http://127.0.0.1:${port}/api/song-stream?path=${encodeURIComponent(song.path)}`
  return url
}

export function getBackgroundUrl({
  id,
  port = 31047,
  thumb = false,
}: {
  id: string
  port?: number
  thumb?: boolean
}) {
  const query = thumb
    ? `?id=${encodeURIComponent(id)}&thumb=true`
    : `?id=${encodeURIComponent(id)}`
  const url = `http://127.0.0.1:${port}/api/background${query}`
  return url
}
