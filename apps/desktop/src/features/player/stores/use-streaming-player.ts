import { create } from "zustand"
import { platformService } from "@/infrastructure/platform"
import {
  DEFAULT_PLAYER_VOLUME,
  registerVolumeSubscriber,
  syncPlayerVolume,
} from "./volume-sync"
import type { TYoutubeSearchResult } from "@/features/youtube-search/types"
import { getAdjacentSong } from "@/shared/helpers/get-adjacent-song"
import { getRandomSong } from "@/shared/helpers/get-random-song"

export type StreamingPlayerState = "idle" | "loading" | "playing" | "paused"

interface StreamingPlayerStore {
  currentTrack: TYoutubeSearchResult | null
  queue: readonly TYoutubeSearchResult[]
  isShuffle: boolean
  isLoop: boolean
  playerState: StreamingPlayerState
  isSeeking: boolean
  hasEnded: boolean
  duration: number
  progress: number
  volume: number
  trackChangeTimestamp: number

  setCurrentTrack: (
    track: TYoutubeSearchResult | null,
    queue?: readonly TYoutubeSearchResult[],
  ) => void
  setQueue: (queue: readonly TYoutubeSearchResult[]) => void
  removeFromQueue: (trackId: string) => void
  setIsShuffle: (isShuffle: boolean) => void
  setIsLoop: (isLoop: boolean) => void
  toggleShuffle: () => void
  toggleLoop: () => void
  nextTrack: () => void
  prevTrack: () => void
  setPlayerState: (state: StreamingPlayerState) => void
  setIsSeeking: (isSeeking: boolean) => void
  setDuration: (duration: number) => void
  setProgress: (progress: number) => void
  setVolume: (volume: number) => void
  play: () => void
  pause: () => void
  togglePlay: () => void
  seekTo: (time: number) => void
  stop: () => void
}

export const useStreamingPlayerStore = create<StreamingPlayerStore>(
  (set, get) => ({
    currentTrack: null,
    queue: [],
    isShuffle: false,
    isLoop: false,
    playerState: "idle",
    isSeeking: false,
    hasEnded: false,
    duration: 0,
    progress: 0,
    volume: DEFAULT_PLAYER_VOLUME,
    trackChangeTimestamp: 0,

    setCurrentTrack: (track, queue) =>
      set((prev) => {
        if (prev.currentTrack?.id === track?.id && prev.currentTrack !== null) {
          return queue !== undefined ? { queue } : prev
        }
        return {
          currentTrack: track,
          queue: queue !== undefined ? queue : prev.queue,
          duration: track?.duration ?? 0,
          progress: 0,
          hasEnded: false,
          playerState: track ? "loading" : "idle",
          trackChangeTimestamp: Date.now(),
        }
      }),
    setQueue: (queue) => set({ queue }),
    removeFromQueue: (trackId) =>
      set((state) => ({
        queue: state.queue.filter((t) => t.id !== trackId),
      })),
    setIsShuffle: (isShuffle) =>
      set({
        isShuffle,
        ...(isShuffle ? { isLoop: false } : {}),
      }),
    setIsLoop: (isLoop) =>
      set({
        isLoop,
        ...(isLoop ? { isShuffle: false } : {}),
      }),
    toggleShuffle: () =>
      set((state) => {
        const nextShuffle = !state.isShuffle
        return {
          isShuffle: nextShuffle,
          ...(nextShuffle ? { isLoop: false } : {}),
        }
      }),
    toggleLoop: () =>
      set((state) => {
        const nextLoop = !state.isLoop
        return {
          isLoop: nextLoop,
          ...(nextLoop ? { isShuffle: false } : {}),
        }
      }),
    nextTrack: () => {
      const { queue, currentTrack, isShuffle } = get()
      if (queue.length === 0) return
      const next = isShuffle
        ? getRandomSong(queue, currentTrack)
        : getAdjacentSong(queue, currentTrack, 1)
      if (!next || next.id === currentTrack?.id) return
      get().setCurrentTrack(next)
      get().play()
    },
    prevTrack: () => {
      const { queue, currentTrack, isShuffle } = get()
      if (queue.length === 0) return
      const prev = isShuffle
        ? getRandomSong(queue, currentTrack)
        : getAdjacentSong(queue, currentTrack, -1)
      if (!prev || prev.id === currentTrack?.id) return
      get().setCurrentTrack(prev)
      get().play()
    },

    setPlayerState: (state) =>
      set((prev) => (prev.playerState === state ? prev : { playerState: state })),
    setIsSeeking: (isSeeking) =>
      set((prev) => (prev.isSeeking === isSeeking ? prev : { isSeeking })),
    setDuration: (duration) =>
      set((prev) => (prev.duration === duration ? prev : { duration })),
    setProgress: (progress) =>
      set((prev) => (prev.progress === progress ? prev : { progress })),
    setVolume: (volume) => {
      syncPlayerVolume(volume)
    },

    play: () => {
      const { playerState, currentTrack, volume, progress, hasEnded } = get()
      if (!currentTrack) return

      // If user paused manually during playback (and track hasn't ended), resume playback
      if (playerState === "paused" && !hasEnded && progress > 0) {
        set({ playerState: "playing" })
        platformService.invoke("streaming_audio_resume").catch(() => {})
      } else {
        // Track ended, was idle, or restart requested: reload and play from start/progress
        set({ playerState: "loading", hasEnded: false })
        const startPos = hasEnded ? 0 : progress > 0 ? progress : undefined
        platformService
          .invoke("streaming_audio_play", {
            videoId: currentTrack.id,
            volume: volume / 100,
            startPosSecs: startPos,
          })
          .then(() => {
            set({ playerState: "playing", hasEnded: false })
          })
          .catch((err) => {
            console.error("Failed to play streaming audio via rodio:", err)
            set({ playerState: "idle", hasEnded: false })
          })
      }
    },

    pause: () => {
      set({ playerState: "paused" })
      platformService.invoke("streaming_audio_pause").catch(() => {})
    },

    togglePlay: () => {
      const { playerState, play, pause } = get()
      if (playerState === "playing") {
        pause()
      } else {
        play()
      }
    },

    seekTo: (time: number) => {
      const { duration, currentTrack, volume, hasEnded } = get()
      const max = duration || 0
      const clamped = max > 0 ? Math.min(Math.max(0, time), max) : Math.max(0, time)
      set({ progress: clamped })

      if (hasEnded && currentTrack) {
        set({ playerState: "loading", hasEnded: false })
        platformService
          .invoke("streaming_audio_play", {
            videoId: currentTrack.id,
            volume: volume / 100,
            startPosSecs: clamped,
          })
          .then(() => {
            set({ playerState: "playing", hasEnded: false })
          })
          .catch(() => {
            set({ playerState: "idle" })
          })
      } else {
        platformService
          .invoke("streaming_audio_seek", { positionSecs: clamped })
          .catch(() => {})
      }
    },

    stop: () => {
      platformService.invoke("streaming_audio_stop").catch(() => {})
      set({
        currentTrack: null,
        playerState: "idle",
        hasEnded: false,
        progress: 0,
        duration: 0,
      })
    },
  })
)

registerVolumeSubscriber((vol) => {
  if (useStreamingPlayerStore.getState().volume !== vol) {
    useStreamingPlayerStore.setState({ volume: vol })
  }
})

