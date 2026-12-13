import { describe, expect, it } from 'vitest'
import { extractResolveError } from '@/features/download-songs/hooks/resolve-error'

describe('extractResolveError', () => {
  it('extracts code and technical detail from a typed backend error', () => {
    expect(
      extractResolveError({
        code: 'video_unavailable',
        message: 'ERROR: [youtube] x: Video unavailable',
      }),
    ).toEqual({
      code: 'video_unavailable',
      message: 'ERROR: [youtube] x: Video unavailable',
    })
  })

  it('maps unknown backend codes to unknown', () => {
    expect(
      extractResolveError({ code: 'something_new', message: 'boom' }).code,
    ).toBe('unknown')
  })

  it('falls back to plain string and Error rejections without a code', () => {
    expect(extractResolveError('network timeout')).toEqual({
      code: undefined,
      message: 'network timeout',
    })
    expect(extractResolveError(new Error('boom'))).toEqual({
      code: undefined,
      message: 'boom',
    })
    expect(extractResolveError(undefined)).toEqual({
      code: undefined,
      message: '',
    })
  })
})
