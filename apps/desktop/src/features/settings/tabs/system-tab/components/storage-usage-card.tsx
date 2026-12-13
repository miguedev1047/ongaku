import { useSuspenseQuery } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import { HugeiconsIcon } from '@hugeicons/react'
import { Database01Icon } from '@hugeicons/core-free-icons'
import { CardWrapper, Show } from '@ongaku/ui'
import { systemHealthQueryOpts } from '@/shared/queries/system-health'

function formatStorage(bytes: number): string {
  if (bytes >= 1024 ** 3) return `${(bytes / 1024 ** 3).toFixed(2)} GB`
  if (bytes >= 1024 ** 2) return `${(bytes / 1024 ** 2).toFixed(1)} MB`
  if (bytes >= 1024) return `${Math.round(bytes / 1024)} KB`
  return `${bytes} B`
}

export function StorageUsageCard() {
  const { t } = useTranslation()
  const { data: health } = useSuspenseQuery(systemHealthQueryOpts())

  const library = health.directories.find((dir) => dir.id === 'library')
  const cache = health.directories.find((dir) => dir.id === 'cache')

  const rows = [
    {
      id: 'library',
      label: t('settings.tabs.system.storage.library'),
      dir: library,
    },
    {
      id: 'cache',
      label: t('settings.tabs.system.storage.cache'),
      dir: cache,
    },
  ]

  return (
    <CardWrapper>
      <div className='flex items-center gap-2.5'>
        <div className='flex size-8 items-center justify-center rounded-md bg-primary/10 text-primary'>
          <HugeiconsIcon icon={Database01Icon} />
        </div>
        <div>
          <h2 className='text-sm font-semibold text-foreground'>
            {t('settings.tabs.system.storage.title')}
          </h2>
          <p className='text-xs text-muted-foreground'>
            {t('settings.tabs.system.storage.description')}
          </p>
        </div>
      </div>

      <div className='space-y-2'>
        {rows.map((row) => (
          <Show key={row.id} when={row.dir}>
            {(dir) => (
              <div className='flex items-center justify-between gap-3 rounded-md border border-border/30 bg-muted/30 p-2.5'>
                <div className='min-w-0 flex-1'>
                  <span className='text-xs font-semibold text-foreground'>
                    {row.label}
                  </span>
                  <p
                    className='mt-0.5 truncate font-mono text-2xs text-muted-foreground'
                    title={dir.path}
                  >
                    {dir.path}
                  </p>
                </div>
                <span className='shrink-0 font-mono text-xs font-medium text-foreground tabular-nums'>
                  {formatStorage(dir.sizeBytes ?? 0)}
                </span>
              </div>
            )}
          </Show>
        ))}
      </div>
    </CardWrapper>
  )
}
