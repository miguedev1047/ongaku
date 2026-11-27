import type { ComponentProps, ReactNode } from 'react'
import { cn } from 'cn'

interface YoutubeResultsGridProps extends ComponentProps<'ul'> {
  toolbar: ReactNode
}

export function YoutubeResultsGrid({
  toolbar,
  children,
  className,
  ...props
}: YoutubeResultsGridProps) {
  return (
    <div className='@container size-full overflow-y-auto no-scrollbar scroll-fade-y'>
      <div className='mb-3 px-1'>{toolbar}</div>
      <ul
        className={cn(
          'grid grid-cols-1 gap-3 px-1 pb-16 @md:grid-cols-2 @2xl:grid-cols-3 @4xl:grid-cols-4',
          className,
        )}
        {...props}
      >
        {children}
      </ul>
    </div>
  )
}
