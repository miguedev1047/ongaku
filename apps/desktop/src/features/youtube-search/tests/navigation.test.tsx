import { describe, it, expect, vi } from 'vitest'
import {
  render,
  waitFor,
  act,
  screen,
  fireEvent,
  within,
} from '@testing-library/react'
import { RouterProvider } from '@tanstack/react-router'
import { createTestRouter } from '@/shared/test'
import { platformService } from '@/infrastructure/platform'
import { useActivePlayerStore } from '@/features/player/stores/use-active-player'

describe('YouTube Search Feature: Navigation', () => {
  it('navigates cleanly to /search-youtube with valid search params', async () => {
    const { router } = createTestRouter('/playlists')
    await act(async () => {
      await router.load()
    })

    const { unmount } = render(<RouterProvider router={router} />)

    const start = performance.now()
    await act(async () => {
      await router.navigate({ to: '/search-youtube', search: { q: 'lofi' } })
      await router.load()
    })
    const duration = performance.now() - start

    await waitFor(() => {
      expect(router.state.location.pathname).toBe('/search-youtube')
    })

    expect(duration).toBeLessThan(400)
    unmount()
  })

  it('plays from a result card and updates the original sidebar preview on the same route', async () => {
    const item = {
      id: 'abcdefghijk',
      title: 'Test result',
      channel: 'Test channel',
      thumbnail: 'https://i.ytimg.com/vi/abcdefghijk/hqdefault.jpg',
      duration: 120,
      url: 'https://www.youtube.com/watch?v=abcdefghijk',
    }
    const originalInvoke = platformService.invoke
    const invoke = vi
      .spyOn(platformService, 'invoke')
      .mockImplementation((command, args) => {
        if (command === 'search_youtube') return Promise.resolve([item])
        return originalInvoke(command, args)
      })

    const { router } = createTestRouter('/search-youtube?q=test')
    let unmount: (() => void) | undefined
    try {
      await act(async () => await router.load())
      ;({ unmount } = render(<RouterProvider router={router} />))
      const play = await screen.findByRole('button', {
        name: 'Play Test result',
      })
      const select = screen.getByRole('checkbox', {
        name: 'Select Test result',
      })
      fireEvent.click(select)
      expect(select).toBeChecked()
      expect(invoke).not.toHaveBeenCalledWith(
        'streaming_audio_play',
        expect.anything(),
      )

      fireEvent.click(play)
      const aside = screen.getByRole('complementary', {
        name: 'Current YouTube track',
      })
      expect(
        within(aside).getByRole('img', { name: item.title }),
      ).toHaveAttribute('src', item.thumbnail)
      expect(
        within(aside).getByRole('heading', { name: item.title }),
      ).toBeInTheDocument()
      expect(within(aside).getByText(item.channel)).toBeInTheDocument()
      expect(
        await within(aside).findByRole('button', {
          name: 'Pause',
        }),
      ).toBeEnabled()
      expect(router.state.location.pathname).toBe('/search-youtube')
      expect(invoke).toHaveBeenCalledWith(
        'streaming_audio_play',
        expect.objectContaining({ videoId: item.id }),
      )
      expect(
        await screen.findByRole('button', { name: 'Pause Test result' }),
      ).toBeInTheDocument()
    } finally {
      unmount?.()
      useActivePlayerStore.getState().resetActivePlayer()
      invoke.mockRestore()
    }
  })
})
