import { PauseIcon, PlayIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { Checkbox, CoverImage, Show, Spinner } from '@ongaku/ui'
import { cn } from 'cn'
import { useTranslation } from 'react-i18next'
import {
  SearchSongActions,
  SearchSongContextMenu,
} from '@/features/youtube-search/components/song-actions'
import { useSearchSongActions } from '@/features/youtube-search/components/song-actions/hooks'
import { useSearchBatchStore } from '@/features/youtube-search/stores/use-search-batch'
import type { TYoutubeSearchResult } from '@/features/youtube-search/types'
import { formatDuration } from '@/shared/helpers/format-duration'

interface YoutubeCardProps {
  item: TYoutubeSearchResult
  queue?: readonly TYoutubeSearchResult[]
}

export function SearchYoutubeItem({ item, queue }: YoutubeCardProps) {
  const { t } = useTranslation()
  const actions = useSearchSongActions({ item, queue })
  const selected = useSearchBatchStore((state) =>
    Boolean(state.selectedMap[item.id]),
  )
  const toggleSelect = useSearchBatchStore((state) => state.toggleSelect)
  const playLabel = actions.isPlaying ? t('player.pause') : t('player.play')

  return (
    <SearchSongContextMenu item={item} actions={actions}>
      <article
        className={cn(
          'relative min-w-0 rounded-lg border border-border/60 bg-card/60',
          actions.isCurrentTrack && 'border-primary/70',
        )}
      >
        <button
          type='button'
          aria-label={`${playLabel} ${item.title}`}
          aria-busy={actions.isLoading}
          disabled={actions.isLoading}
          onClick={actions.togglePlayback}
          onKeyDown={(event) => {
            if (event.key === ' ') event.stopPropagation()
          }}
          className='group block w-full cursor-pointer rounded-lg p-2 pb-3 text-left focus-visible:outline-2 focus-visible:outline-ring disabled:cursor-wait'
        >
          <div className='relative aspect-video overflow-hidden rounded-md bg-muted'>
            <Show when={item?.thumbnail}>
              {(thumbnail) => <CoverImage src={thumbnail} alt={item.title} />}
            </Show>

            <div
              aria-hidden='true'
              className={cn(
                'pointer-events-none absolute inset-0 grid place-items-center bg-black/25 opacity-0 transition-opacity group-hover:opacity-100 group-focus-visible:opacity-100',
                (actions.isLoading || actions.isPlaying) && 'opacity-100',
              )}
            >
              <div className='grid size-10 place-items-center rounded-md bg-background/90 text-foreground'>
                <Show
                  when={actions.isLoading}
                  fallback={
                    <HugeiconsIcon
                      icon={actions.isPlaying ? PauseIcon : PlayIcon}
                    />
                  }
                >
                  <Spinner />
                </Show>
              </div>
            </div>
            <Show when={item.duration}>
              {(duration) => (
                <span className='absolute right-2 bottom-2 rounded-sm bg-black/80 px-1.5 py-0.5 text-xs text-white tabular-nums'>
                  {formatDuration(duration)}
                </span>
              )}
            </Show>
          </div>
          <span
            className='mt-2 block truncate pr-10 text-sm font-semibold'
            title={item.title}
          >
            {item.title}
          </span>
          <span className='mt-0.5 block truncate pr-10 text-xs text-muted-foreground'>
            {item.channel}
          </span>
        </button>
        <Checkbox
          aria-label={`Select ${item.title}`}
          checked={selected}
          onCheckedChange={() => toggleSelect(item)}
          className='absolute top-4 left-4 size-4 cursor-pointer accent-primary'
        />
        <SearchSongActions
          item={item}
          actions={actions}
          variant='ghost'
          className='absolute right-2 bottom-2'
        />
      </article>
    </SearchSongContextMenu>
  )
}
