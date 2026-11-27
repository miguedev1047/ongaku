import { cn } from 'cn'
import { Skeleton } from '@ongaku/ui'
import { Spinner } from '@ongaku/ui'
import { YoutubeResultsGrid } from '@/features/youtube-search/components/results-grid'
import { YoutubeIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useTranslation } from 'react-i18next'
import { Show } from '@ongaku/ui'
import { RoutePendingState } from '@/components/feedback/route-ui-state'

interface YoutubeItemSkeletonProps {
  titleWidth?: string
  channelWidth?: string
  durationWidth?: string
  className?: string
}

export function YoutubeItemSkeleton({
  titleWidth = 'w-3/5',
  channelWidth = 'w-28',
  durationWidth = 'w-8',
  className,
}: YoutubeItemSkeletonProps) {
  return (
    <div
      aria-hidden='true'
      className={cn(
        'pointer-events-none relative min-w-0 select-none rounded-lg border border-border/60 bg-card/60 p-2 pb-3',
        className,
      )}
    >
      <div className='relative aspect-video overflow-hidden rounded-md'>
        <Skeleton className='size-full' />
        <Skeleton className='absolute top-2 left-2 size-4 bg-muted-foreground/15' />
        <Skeleton
          className={cn(
            'absolute right-2 bottom-2 h-5 bg-muted-foreground/15',
            durationWidth,
          )}
        />
      </div>
      <div className='mt-2 flex h-5 items-center pr-10'>
        <Skeleton className={cn('h-3.5 max-w-full', titleWidth)} />
      </div>
      <div className='mt-0.5 flex h-4 items-center pr-10'>
        <Skeleton className={cn('h-3 max-w-full opacity-60', channelWidth)} />
      </div>
      <Skeleton className='absolute right-2 bottom-2 size-8 opacity-60' />
    </div>
  )
}

const DEFAULT_SKELETON_ITEMS = [
  { titleWidth: 'w-3/5', channelWidth: 'w-28', durationWidth: 'w-8' },
  { titleWidth: 'w-4/5', channelWidth: 'w-36', durationWidth: 'w-10' },
  { titleWidth: 'w-1/2', channelWidth: 'w-24', durationWidth: 'w-7' },
  { titleWidth: 'w-3/4', channelWidth: 'w-32', durationWidth: 'w-9' },
  { titleWidth: 'w-2/3', channelWidth: 'w-20', durationWidth: 'w-8' },
  { titleWidth: 'w-5/6', channelWidth: 'w-28', durationWidth: 'w-10' },
  { titleWidth: 'w-3/5', channelWidth: 'w-32', durationWidth: 'w-8' },
  { titleWidth: 'w-1/2', channelWidth: 'w-24', durationWidth: 'w-9' },
]

export interface YoutubeSearchSkeletonProps {
  count?: number
  className?: string
}

export function YoutubeSearchSkeleton({
  count = 8,
  className,
}: YoutubeSearchSkeletonProps) {
  const { t } = useTranslation()

  return (
    <YoutubeResultsGrid
      className={className}
      aria-label={t('youtube_search.loading')}
      aria-busy='true'
      toolbar={
        <div className='flex h-4 items-center gap-2' aria-hidden='true'>
          <Skeleton className='size-4' />
          <Skeleton className='h-3 w-24' />
        </div>
      }
    >
      {Array.from({ length: count }).map((_, index) => {
        const item =
          DEFAULT_SKELETON_ITEMS[index % DEFAULT_SKELETON_ITEMS.length]
        return (
          <li key={index} className='min-w-0'>
            <YoutubeItemSkeleton
              titleWidth={item.titleWidth}
              channelWidth={item.channelWidth}
              durationWidth={item.durationWidth}
            />
          </li>
        )
      })}
    </YoutubeResultsGrid>
  )
}

export interface YoutubeLoadingSpinnerProps {
  message?: string
  submessage?: string
  className?: string
}

export function YoutubeLoadingSpinner({
  message,
  submessage,
  className,
}: YoutubeLoadingSpinnerProps) {
  const { t } = useTranslation()
  const displayMessage = message ?? t('youtube_search.loading')
  const displaySubmessage = submessage ?? t('youtube_search.fetching_metadata')

  return (
    <div
      className={cn(
        'relative w-full h-full min-h-65 flex flex-col items-center justify-center p-8 text-center gap-4',
        className,
      )}
      role='status'
      aria-live='polite'
    >
      <div className='relative flex items-center justify-center size-12  bg-muted/60 border border-border/50 shadow-xs'>
        <HugeiconsIcon
          icon={YoutubeIcon}
          className='size-5 text-muted-foreground/70'
        />
        <Spinner className='absolute inset-0 size-full text-primary/80' />
      </div>

      <div className='flex flex-col items-center gap-1'>
        <p className='text-sm font-medium tracking-tight text-foreground'>
          {displayMessage}
        </p>
        <Show when={Boolean(displaySubmessage)}>
          <p className='text-xs text-muted-foreground animate-pulse'>
            {displaySubmessage}
          </p>
        </Show>
      </div>
    </div>
  )
}

export function YoutubeSongInfoSkeleton({ className }: { className?: string }) {
  return (
    <div
      className={cn(
        'flex flex-col gap-3 p-4 border rounded-xl bg-card/60 backdrop-blur-sm shadow-sm h-full',
        className,
      )}
    >
      <Skeleton className='relative aspect-video w-full rounded-lg' />
      <div className='flex flex-col gap-2 min-w-0 pt-1'>
        <Skeleton className='h-4 w-4/5 rounded-sm' />
        <Skeleton className='h-3 w-1/2 rounded-sm opacity-70' />
      </div>
      <div className='flex items-center gap-2 pt-3 border-t border-border/50 mt-auto'>
        <Skeleton className='h-8 flex-1 rounded-md' />
        <Skeleton className='size-8 rounded-md' />
      </div>
    </div>
  )
}

export interface YoutubeLoadingProps {
  variant?: 'skeleton' | 'spinner'
  count?: number
  message?: string
  submessage?: string
  className?: string
}

export function YoutubeLoading({
  variant = 'skeleton',
  count = 8,
  message,
  submessage,
  className,
}: YoutubeLoadingProps) {
  if (variant === 'spinner') {
    return (
      <YoutubeLoadingSpinner
        message={message}
        submessage={submessage}
        className={className}
      />
    )
  }

  return <YoutubeSearchSkeleton count={count} className={className} />
}

export function SearchPending() {
  const { t } = useTranslation()
  return (
    <RoutePendingState
      title={t('routes.search.pending_title')}
      message={t('routes.search.pending_message')}
    />
  )
}
