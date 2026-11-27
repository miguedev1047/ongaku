import { Show } from '@ongaku/ui'
import { YoutubeSongInfo } from '@/features/youtube-search/components/youtube-song-info'
import type { TYoutubeSearchResult } from '@/features/youtube-search/types'

interface ActiveTrackSidebarProps {
  track: TYoutubeSearchResult | null
}

export function ActiveTrackSidebar({ track }: ActiveTrackSidebarProps) {
  return (
    <Show when={track}>
      {(activeTrack) => (
        <aside
          aria-label='Current YouTube track'
          className='hidden h-full w-72 shrink-0 flex-col overflow-y-auto no-scrollbar md:flex lg:w-80 xl:w-96'
        >
          <YoutubeSongInfo key={activeTrack.id} />
        </aside>
      )}
    </Show>
  )
}
