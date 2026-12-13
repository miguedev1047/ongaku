import { beforeEach, describe, expect, it } from 'vitest'
import { useStreamingPlayerStore } from '@/features/player/stores/use-streaming-player'
import type { TYoutubeSearchResult } from '@/features/youtube-search/types'

function track(id: string): TYoutubeSearchResult {
  return {
    id,
    title: `Track ${id}`,
    channel: 'Channel',
    url: `https://www.youtube.com/watch?v=${id}`,
    duration: 180,
    thumbnail: null,
  }
}

const A = track('a')
const B = track('b')
const C = track('c')
const QUEUE = [A, B, C]

function reset() {
  useStreamingPlayerStore.setState({
    currentTrack: null,
    queue: [],
    isShuffle: false,
    isLoop: false,
    playerState: 'idle',
    progress: 0,
    hasEnded: false,
  })
}

beforeEach(() => {
  reset()
})

describe('streaming queue', () => {
  it('stores the queue context when set with a track', () => {
    useStreamingPlayerStore.getState().setCurrentTrack(B, QUEUE)
    const state = useStreamingPlayerStore.getState()
    expect(state.currentTrack?.id).toBe('b')
    expect(state.queue.map((t) => t.id)).toEqual(['a', 'b', 'c'])
  })

  it('keeps the queue when setCurrentTrack is called without one', () => {
    const state = useStreamingPlayerStore.getState()
    state.setCurrentTrack(A, QUEUE)
    state.setCurrentTrack(B)
    expect(useStreamingPlayerStore.getState().queue).toHaveLength(3)
  })

  it('nextTrack advances sequentially and wraps at the end', () => {
    const state = useStreamingPlayerStore.getState()
    state.setCurrentTrack(A, QUEUE)

    state.nextTrack()
    expect(useStreamingPlayerStore.getState().currentTrack?.id).toBe('b')

    state.nextTrack()
    expect(useStreamingPlayerStore.getState().currentTrack?.id).toBe('c')

    state.nextTrack()
    expect(useStreamingPlayerStore.getState().currentTrack?.id).toBe('a')
  })

  it('prevTrack goes backwards and wraps at the start', () => {
    const state = useStreamingPlayerStore.getState()
    state.setCurrentTrack(A, QUEUE)

    state.prevTrack()
    expect(useStreamingPlayerStore.getState().currentTrack?.id).toBe('c')
  })

  it('nextTrack with shuffle never stays on the current track', () => {
    const state = useStreamingPlayerStore.getState()
    state.setCurrentTrack(A, QUEUE)
    state.setIsShuffle(true)

    for (let i = 0; i < 10; i++) {
      state.setCurrentTrack(A)
      state.nextTrack()
      expect(useStreamingPlayerStore.getState().currentTrack?.id).not.toBe('a')
    }
  })

  it('nextTrack is a no-op for a single-track queue', () => {
    const state = useStreamingPlayerStore.getState()
    state.setCurrentTrack(A, [A])

    state.nextTrack()
    expect(useStreamingPlayerStore.getState().currentTrack?.id).toBe('a')
  })

  it('shuffle and loop are mutually exclusive like the local player', () => {
    const state = useStreamingPlayerStore.getState()

    state.toggleShuffle()
    expect(useStreamingPlayerStore.getState().isShuffle).toBe(true)

    state.toggleLoop()
    const afterLoop = useStreamingPlayerStore.getState()
    expect(afterLoop.isLoop).toBe(true)
    expect(afterLoop.isShuffle).toBe(false)

    state.toggleShuffle()
    const afterShuffle = useStreamingPlayerStore.getState()
    expect(afterShuffle.isShuffle).toBe(true)
    expect(afterShuffle.isLoop).toBe(false)
  })

  it('removeFromQueue removes only the targeted track', () => {
    const state = useStreamingPlayerStore.getState()
    state.setCurrentTrack(A, QUEUE)

    state.removeFromQueue('b')
    expect(useStreamingPlayerStore.getState().queue.map((t) => t.id)).toEqual([
      'a',
      'c',
    ])
  })
})
