import { describe, expect, it } from 'vitest'
import {
  extractDownloadError,
  isDownloadErrorPayload,
} from '@/shared/stores/actions/download-error'

describe('extractDownloadError', () => {
  it('extracts code and technical detail from a typed backend error', () => {
    const err = {
      code: 'format_unavailable',
      message: 'ERROR: [youtube] x: Requested format is not available',
    }
    expect(isDownloadErrorPayload(err)).toBe(true)
    expect(extractDownloadError(err)).toEqual({
      code: 'format_unavailable',
      message: 'ERROR: [youtube] x: Requested format is not available',
    })
  })

  it('maps unknown backend codes to unknown', () => {
    expect(
      extractDownloadError({ code: 'something_new', message: 'boom' }).code,
    ).toBe('unknown')
  })

  it('falls back to plain string and Error rejections without a code', () => {
    expect(extractDownloadError('network timeout')).toEqual({
      code: undefined,
      message: 'network timeout',
    })
    expect(extractDownloadError(new Error('boom'))).toEqual({
      code: undefined,
      message: 'boom',
    })
    expect(extractDownloadError(undefined)).toEqual({
      code: undefined,
      message: '',
    })
  })

  it('rejects payloads without string code/message', () => {
    expect(isDownloadErrorPayload({ code: 42, message: 'x' })).toBe(false)
    expect(isDownloadErrorPayload({ code: 'unknown' })).toBe(false)
    expect(isDownloadErrorPayload(null)).toBe(false)
  })
})
