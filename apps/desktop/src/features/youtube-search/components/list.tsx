import { youtubeSearchQueryOpts } from '@/features/youtube-search/queries'
import { useSuspenseQuery } from '@tanstack/react-query'
import { useSearch } from '@tanstack/react-router'
import { useEffect } from 'react'
import { YoutubeResultsGrid } from '@/features/youtube-search/components/results-grid'
import { SearchYoutubeItem } from '@/features/youtube-search/components/item'
import { SearchBatchBar } from '@/features/youtube-search/components/search-songs-list/search-batch-bar'
import { useSearchBatchStore } from '@/features/youtube-search/stores/use-search-batch'
import {
  Checkbox,
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@ongaku/ui'
import { Show } from '@ongaku/ui'
import { HugeiconsIcon } from '@hugeicons/react'
import { ListIcon } from '@hugeicons/core-free-icons'
import { useTranslation } from 'react-i18next'

interface SearchYoutubeListProps {
  query?: string
}

export function SearchYoutubeList({ query }: SearchYoutubeListProps = {}) {
  const { t } = useTranslation()
  const { q } = useSearch({ from: '/search-youtube/' })
  const activeQuery = query ?? q

  const { data: rawResults } = useSuspenseQuery(
    youtubeSearchQueryOpts(activeQuery),
  )
  const results = rawResults ?? []
  const allSelected = useSearchBatchStore((state) =>
    state.isAllSelected(results),
  )
  const selectAll = useSearchBatchStore((state) => state.selectAll)

  useEffect(() => {
    const clearSelection = useSearchBatchStore.getState().clear
    clearSelection()
    return clearSelection
  }, [activeQuery])

  return (
    <Show
      when={results.length > 0}
      fallback={
        <div className='h-full flex flex-col items-center justify-center text-center p-8 gap-3 text-muted-foreground'>
          <Empty className='py-16'>
            <EmptyHeader>
              <EmptyMedia variant='icon'>
                <HugeiconsIcon icon={ListIcon} />
              </EmptyMedia>
              <EmptyTitle>{t('youtube_search.no_results')}</EmptyTitle>
              <EmptyDescription>
                {t('youtube_search.no_results_desc')}
              </EmptyDescription>
            </EmptyHeader>
          </Empty>
        </div>
      }
    >
      <>
        <YoutubeResultsGrid
          toolbar={
            <label className='flex w-fit cursor-pointer items-center gap-2 text-xs text-muted-foreground'>
              <Checkbox
                checked={allSelected}
                onCheckedChange={() => selectAll(results)}
                className='size-4 cursor-pointer accent-primary'
              />
              {t('common.select_all_songs')}
            </label>
          }
        >
          {results.map((item) => (
            <li key={item.id} className='min-w-0'>
              <SearchYoutubeItem item={item} queue={results} />
            </li>
          ))}
        </YoutubeResultsGrid>
        <SearchBatchBar />
      </>
    </Show>
  )
}
