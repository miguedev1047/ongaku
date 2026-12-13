import { useLocalPlayerStore, useActivePlayerStore, useStreamingPlayerStore } from "@/features/player/stores"
import { getAdjacentSong } from "@/shared/helpers/get-adjacent-song"
import { getRandomSong } from "@/shared/helpers/get-random-song"

export function usePlaybackActions() {
  const play = () => {
    useLocalPlayerStore.getState().play()
  }

  const pause = () => {
    useLocalPlayerStore.getState().pause()
  }

  const togglePlay = () => {
    useLocalPlayerStore.getState().togglePlay()
  }

  const nextTrack = () => {
    if (useActivePlayerStore.getState().activePlayer === 'streaming') {
      useStreamingPlayerStore.getState().nextTrack()
      return
    }

    const { isShuffle, currentSong, queue, setDirection } =
      useLocalPlayerStore.getState()

    if (!queue || queue.length === 0) return

    setDirection(1)

    if (isShuffle) {
      const randomSong = getRandomSong(queue, currentSong)
      if (randomSong) useActivePlayerStore.getState().playSong(randomSong)
      return
    }

    const next = getAdjacentSong(queue, currentSong, 1)
    if (next) useActivePlayerStore.getState().playSong(next)
  }

  const prevTrack = () => {
    if (useActivePlayerStore.getState().activePlayer === 'streaming') {
      useStreamingPlayerStore.getState().prevTrack()
      return
    }

    const { isShuffle, currentSong, queue, setDirection } =
      useLocalPlayerStore.getState()

    if (!queue || queue.length === 0) return

    setDirection(-1)

    if (isShuffle) {
      const randomSong = getRandomSong(queue, currentSong)
      if (randomSong) useActivePlayerStore.getState().playSong(randomSong)
      return
    }

    const prev = getAdjacentSong(queue, currentSong, -1)
    if (prev) useActivePlayerStore.getState().playSong(prev)
  }

  const seekTo = (time: number) => {
    useLocalPlayerStore.getState().seekTo(time)
  }

  return {
    play,
    pause,
    togglePlay,
    nextTrack,
    prevTrack,
    seekTo
  }
}
