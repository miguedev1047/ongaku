import { beforeEach, describe, expect, it } from 'vitest'
import { useStreamingPlayerStore } from '@/features/player/stores/use-streaming-player'
import { useLocalPlayerStore } from '@/features/player/stores/use-local-player'
import { useActivePlayerStore } from '@/features/player/stores/use-active-player'
import type { TYoutubeSearchResult } from '@/features/youtube-search/types'
import type { TPlaylistSong } from '@/features/playlist-songs/types'

const LOCAL_SONG: TPlaylistSong = {
  id: 'local-1',
  name: 'Local Song',
  path: '/music/local-1.mp3',
  created: 0,
  playlist_name: 'Mix',
  metadata: { duration: 200, artist: 'Artist', album: 'Album' },
}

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
  useLocalPlayerStore.setState({
    currentSong: null,
    queue: [],
    playerState: 'idle',
    progress: 0,
    duration: 0,
  })
  useActivePlayerStore.setState({ activePlayer: null, activePlaylist: '' })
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

  it('playStream clears the local selection while keeping its queue', () => {
    useLocalPlayerStore.setState({
      currentSong: LOCAL_SONG,
      queue: [LOCAL_SONG],
      playerState: 'playing',
      duration: 200,
    })
    useActivePlayerStore.setState({ activePlayer: 'local' })

    useActivePlayerStore.getState().playStream(B, QUEUE)

    const local = useLocalPlayerStore.getState()
    expect(local.currentSong).toBeNull()
    expect(local.playerState).toBe('idle')
    expect(local.queue.map((s) => s.id)).toEqual(['local-1'])

    const active = useActivePlayerStore.getState()
    expect(active.activePlayer).toBe('streaming')
    expect(useStreamingPlayerStore.getState().currentTrack?.id).toBe('b')
  })

  it('playSong clears the streaming track while keeping its queue', () => {
    useStreamingPlayerStore.getState().setCurrentTrack(A, QUEUE)
    useActivePlayerStore.setState({ activePlayer: 'streaming' })

    useActivePlayerStore.getState().playSong(LOCAL_SONG)

    expect(useStreamingPlayerStore.getState().currentTrack).toBeNull()
    expect(useStreamingPlayerStore.getState().queue).toHaveLength(3)
    expect(useLocalPlayerStore.getState().currentSong?.id).toBe('local-1')
    expect(useActivePlayerStore.getState().activePlayer).toBe('local')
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
