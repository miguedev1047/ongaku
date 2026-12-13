import { useHotkey } from "@tanstack/react-hotkeys"
import { useStreamingPlayerStore } from "@/features/player/stores"
import {
  PlayerControls,
  PlayerPlayButton,
  PlayerPreviousButton,
  PlayerNextButton,
  PlayerShuffleButton,
  PlayerLoopButton
} from "@/components/ui/player"

export function StreamingControls() {
  const isLoading = useStreamingPlayerStore((s) => s.playerState === "loading")
  const isPlaying = useStreamingPlayerStore((s) => s.playerState == "playing")
  const isShuffle = useStreamingPlayerStore((s) => s.isShuffle)
  const isLoop = useStreamingPlayerStore((s) => s.isLoop)
  const hasQueue = useStreamingPlayerStore((s) => s.queue.length > 1)
  const togglePlay = useStreamingPlayerStore((s) => s.togglePlay)
  const nextTrack = useStreamingPlayerStore((s) => s.nextTrack)
  const prevTrack = useStreamingPlayerStore((s) => s.prevTrack)
  const toggleShuffle = useStreamingPlayerStore((s) => s.toggleShuffle)
  const toggleLoop = useStreamingPlayerStore((s) => s.toggleLoop)

  // Same single-key shortcuts as the local player (N/P/S/R). Seek ±5s stays
  // on ArrowLeft/ArrowRight via usePlayerShortcuts.
  useHotkey("N", () => nextTrack())
  useHotkey("P", () => prevTrack())
  useHotkey("S", () => toggleShuffle())
  useHotkey("R", () => toggleLoop())

  return (
    <PlayerControls>
      <PlayerShuffleButton
        isShuffle={isShuffle}
        onClick={toggleShuffle}
      />
      <PlayerPreviousButton
        onClick={prevTrack}
        disabled={isLoading || !hasQueue}
      />
      <PlayerPlayButton
        isPlaying={isPlaying}
        isLoading={isLoading}
        onClick={togglePlay}
      />
      <PlayerNextButton
        onClick={nextTrack}
        disabled={isLoading || !hasQueue}
      />
      <PlayerLoopButton
        isLoop={isLoop}
        onClick={toggleLoop}
      />
    </PlayerControls>
  )
}
