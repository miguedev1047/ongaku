import { HugeiconsIcon } from '@hugeicons/react'
import {
  ListMusicIcon,
  MultiplicationSignIcon,
  PlayIcon,
  VolumeHighIcon,
} from '@hugeicons/core-free-icons'
import {
  Button,
  CoverImage,
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
  SheetTrigger,
  Show,
} from '@ongaku/ui'
import { useTranslation } from 'react-i18next'
import { cn } from 'cn'
import {
  useActivePlayerStore,
  useStreamingPlayerStore,
} from '@/features/player/stores'
import { QueueEmpty } from '@/features/player/components/queue/queue-empty'
import { formatDuration } from '@/shared/helpers/format-duration'
import type { TYoutubeSearchResult } from '@/features/youtube-search/types'

export function StreamingQueueSheet() {
  const { t } = useTranslation()
  const queue = useStreamingPlayerStore((state) => state.queue)
  const currentTrack = useStreamingPlayerStore((state) => state.currentTrack)
  const removeFromQueue = useStreamingPlayerStore(
    (state) => state.removeFromQueue,
  )
  const playStream = useActivePlayerStore((state) => state.playStream)

  const handlePlay = (track: TYoutubeSearchResult) => {
    playStream(track, queue)
  }

  return (
    <Sheet>
      <SheetTrigger
        render={
          <Button
            size='icon-sm'
            variant='ghost-muted'
            aria-label={t('player.queue_title')}
          >
            <HugeiconsIcon icon={ListMusicIcon} />
          </Button>
        }
      />

      <SheetContent
        side='right'
        className='flex h-full w-full flex-col gap-0 p-0 sm:max-w-md'
      >
        <div className='border-b border-border bg-card/40'>
          <SheetHeader className='flex flex-col gap-1 px-4 py-3.5'>
            <div className='flex items-center justify-between pr-6'>
              <SheetTitle>{t('player.queue_title')}</SheetTitle>
            </div>
            <SheetDescription className='flex items-center gap-1.5'>
              <Show when={currentTrack}>
                {(track) => (
                  <span className='max-w-35 truncate font-medium text-foreground'>
                    {track.channel}
                  </span>
                )}
              </Show>
              <span>•</span>
              <span>
                {t('player.queue_count', { count: queue.length })}
              </span>
            </SheetDescription>
          </SheetHeader>
        </div>

        <Show when={queue.length > 0} fallback={<QueueEmpty />}>
          <div className='no-scrollbar size-full flex-1 overflow-y-auto px-2 py-2'>
            {queue.map((track, index) => {
              const isActive = track.id === currentTrack?.id
              return (
                <div
                  key={track.id}
                  onClick={() => handlePlay(track)}
                  className={cn(
                    'group relative flex h-12.5 cursor-pointer select-none items-center gap-3 rounded-md px-2.5 text-xs transition-colors hover:bg-muted/60',
                    isActive
                      ? 'bg-muted/80 font-medium text-foreground'
                      : 'text-foreground',
                  )}
                >
                  <div className='flex w-5 shrink-0 items-center justify-center text-center font-mono text-xs text-muted-foreground'>
                    <Show
                      when={isActive}
                      fallback={
                        <>
                          <span className='group-hover:hidden'>{index + 1}</span>
                          <HugeiconsIcon
                            icon={PlayIcon}
                            className='hidden size-3 text-foreground group-hover:block'
                          />
                        </>
                      }
                    >
                      <HugeiconsIcon
                        icon={VolumeHighIcon}
                        className='size-3.5 animate-pulse text-primary'
                      />
                    </Show>
                  </div>

                  <div className='relative size-9 shrink-0 overflow-hidden rounded-md bg-muted border border-border/50'>
                    <CoverImage
                      src={track.thumbnail ?? undefined}
                      alt={track.title}
                      className='size-full object-cover'
                    />
                  </div>

                  <div className='flex min-w-0 flex-1 flex-col pr-1'>
                    <span className='truncate font-medium'>{track.title}</span>
                    <span className='truncate text-muted-foreground'>
                      {track.channel}
                    </span>
                  </div>

                  <span className='shrink-0 font-mono text-muted-foreground tabular-nums'>
                    {track.duration ? formatDuration(track.duration) : '--:--'}
                  </span>

                  <Button
                    size='icon-xs'
                    variant='ghost'
                    aria-label={t('common.remove')}
                    className='shrink-0 opacity-0 group-hover:opacity-100'
                    onClick={(event) => {
                      event.stopPropagation()
                      removeFromQueue(track.id)
                    }}
                  >
                    <HugeiconsIcon icon={MultiplicationSignIcon} />
                  </Button>
                </div>
              )
            })}
          </div>
        </Show>
      </SheetContent>
    </Sheet>
  )
}
