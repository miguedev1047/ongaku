import { useYoutubePlayback } from "@/features/youtube-search/hooks"
import { useDownloadToPlaylist } from "@/features/download-queue/hooks"
import { useActivePlayerStore } from "@/features/player/stores"
import { platformService } from "@/infrastructure/platform"
import { toast } from "sonner"
import type { TYoutubeSearchResult } from "@/features/youtube-search/types"
import { useTranslation } from "react-i18next"

interface UseSearchSongActionsProps {
  item: TYoutubeSearchResult
  queue?: readonly TYoutubeSearchResult[]
}

export function useSearchSongActions({ item, queue }: UseSearchSongActionsProps) {
  const { t } = useTranslation()
  const { isCurrentTrack, isPlaying, isLoading, togglePlayback } = useYoutubePlayback(item, queue)
  const { downloadSong } = useDownloadToPlaylist()

  const handleOpenYoutube = async () => {
    try {
      await platformService.openUrl(item.url)
    } catch {
      toast.error(t("toasts.songs.open_browser_error"))
    }
  }

  const handleStartRadio = async () => {
    try {
      const tracks = await platformService.invoke('resolve_playlist_info', {
        url: `https://www.youtube.com/watch?v=${item.id}&list=RD${item.id}`,
      })
      if (!tracks?.length) {
        toast.error(t('youtube_search.collection_error'))
        return
      }
      useActivePlayerStore.getState().playStream(tracks[0], tracks)
      toast.success(
        t('youtube_search.radio_started', { count: tracks.length }),
      )
    } catch {
      toast.error(t('youtube_search.collection_error'))
    }
  }

  const handleSelectPlaylist = (playlistName: string) => {
    downloadSong(
      {
        id: item.id,
        url: item.url,
        title: item.title,
        artist: item.channel,
        thumbnail: item.thumbnail,
        duration: item.duration,
      },
      playlistName,
    )
  }

  return {
    isCurrentTrack,
    isPlaying,
    isLoading,
    togglePlayback,
    handleOpenYoutube,
    handleStartRadio,
    handleSelectPlaylist,
  }
}
