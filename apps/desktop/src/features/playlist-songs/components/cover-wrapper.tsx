import { Link } from '@tanstack/react-router'
import { TPlaylistSong } from '@/features/playlist-songs/types'
import { Show } from '@ongaku/ui'
import { cn } from 'cn'

interface CoverWrapperProps {
  currentSong: TPlaylistSong | null
  children: React.ReactNode
}

const wrapperClass =
  'size-24 sm:size-32 md:size-36 lg:size-40 shrink-0 overflow-hidden rounded-lg shadow-md border border-border/20'

export function CoverWrapper({ currentSong, children }: CoverWrapperProps) {
  return (
    <Show
      when={currentSong}
      fallback={<figure className={wrapperClass}>{children}</figure>}
    >
      <Link to='/song' preload='render' className={cn(wrapperClass)}>
        {children}
      </Link>
    </Show>
  )
}
