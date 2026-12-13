/**
 * Mirrors Rust `YoutubeResolveErrorCode`
 * (services/youtube/models.rs). The resolve commands return a typed
 * `{ code, message }` payload; the UI shows the localized text for the
 * code and keeps `message` (technical yt-dlp detail) for logs only.
 */
export type ResolveErrorCode =
  | 'video_unavailable'
  | 'private_or_restricted'
  | 'forbidden'
  | 'network_error'
  | 'invalid_url'
  | 'empty_results'
  | 'binaries_unavailable'
  | 'unknown'

export interface ResolveErrorPayload {
  code: ResolveErrorCode
  message: string
}

const KNOWN_CODES: ReadonlySet<string> = new Set<ResolveErrorCode>([
  'video_unavailable',
  'private_or_restricted',
  'forbidden',
  'network_error',
  'invalid_url',
  'empty_results',
  'binaries_unavailable',
  'unknown',
])

export function extractResolveError(err: unknown): {
  code?: ResolveErrorCode
  message: string
} {
  if (
    typeof err === 'object' &&
    err !== null &&
    'code' in err &&
    typeof (err as { code: unknown }).code === 'string' &&
    'message' in err &&
    typeof (err as { message: unknown }).message === 'string'
  ) {
    const { code, message } = err as ResolveErrorPayload
    return { code: KNOWN_CODES.has(code) ? code : 'unknown', message }
  }

  if (typeof err === 'string') return { message: err }
  if (err instanceof Error) return { message: err.message }
  return { message: '' }
}
