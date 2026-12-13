import type { TPlaylistSong } from '@/features/playlist-songs/types'

export interface DownloadProgressPayload {
  id: string
  progress: number
  downloaded_bytes: number
  total_bytes: number
  done: boolean
}

/**
 * Mirrors Rust `DownloadErrorCode` (services/download/models.rs).
 * The backend sends only the code (+ a technical `message` for logs);
 * the UI renders the localized text for the code dynamically.
 */
export type DownloadErrorCode =
  | 'format_unavailable'
  | 'video_unavailable'
  | 'private_or_restricted'
  | 'network_error'
  | 'forbidden'
  | 'live_unsupported'
  | 'invalid_url'
  | 'binaries_unavailable'
  | 'storage_error'
  | 'internal_error'
  | 'unknown'

export interface DownloadErrorPayload {
  code: DownloadErrorCode
  /** Technical detail from yt-dlp/Rust. For logs/debugging, not for display. */
  message: string
}

export interface DownloadItem {
  id: string
  url: string
  title: string
  artist?: string | null
  thumbnail?: string | null
  duration?: number | null
}

export type DownloadTaskStatus =
  | 'queued'
  | 'downloading'
  | 'network-error'
  | 'error'
  | 'on-saved'
  | 'retry'
  | 'cancelled'

export interface DownloadTask {
  id: string
  item: DownloadItem
  playlistName: string
  status: DownloadTaskStatus
  progress: number
  downloadedBytes: number
  totalBytes: number
  error?: string
  resultSong?: TPlaylistSong
  queuedAt: number
  /** Typed backend error code; cards translate it via `download_queue.errors.<code>`. */
  errorCode?: DownloadErrorCode
}
