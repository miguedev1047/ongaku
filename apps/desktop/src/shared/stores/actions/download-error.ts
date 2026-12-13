import type {
  DownloadErrorCode,
  DownloadErrorPayload,
} from '@/shared/types/download.types'

const KNOWN_CODES: ReadonlySet<string> = new Set<DownloadErrorCode>([
  'format_unavailable',
  'video_unavailable',
  'private_or_restricted',
  'network_error',
  'forbidden',
  'live_unsupported',
  'invalid_url',
  'binaries_unavailable',
  'storage_error',
  'internal_error',
  'unknown',
])

export function isDownloadErrorPayload(
  err: unknown,
): err is DownloadErrorPayload {
  return (
    typeof err === 'object' &&
    err !== null &&
    'code' in err &&
    typeof (err as { code: unknown }).code === 'string' &&
    'message' in err &&
    typeof (err as { message: unknown }).message === 'string'
  )
}

/**
 * Normalizes whatever `download_song` rejects with into a typed code plus
 * the technical detail. Structured backend errors (DownloadError from Rust)
 * carry the code; legacy string/Error rejections fall back to undefined code.
 */
export function extractDownloadError(err: unknown): {
  code?: DownloadErrorCode
  message: string
} {
  if (isDownloadErrorPayload(err)) {
    return {
      code: KNOWN_CODES.has(err.code) ? err.code : 'unknown',
      message: err.message,
    }
  }

  if (typeof err === 'string') {
    return { message: err }
  }

  if (err instanceof Error) {
    return { message: err.message }
  }

  return { message: '' }
}
