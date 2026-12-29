import { useCallback, useEffect, useMemo, useRef, useState, type CSSProperties } from 'react'
import { useLibrary } from '@renderer/state/useLibrary'
import { useSettings } from '@renderer/state/useSettings'
import { usePlayer } from '@renderer/state/usePlayer'
import { engine } from '@renderer/player/engine'
import { useArtwork } from '@renderer/state/useArtwork'
import { usePlaylists } from '@renderer/state/usePlaylists'
import {
  applyTheme,
  extractPalette,
  isLightTheme,
  resolvePalette,
  type Palette
} from '@renderer/theme/palette'
import { TopBar } from '@renderer/components/TopBar'
import { LibraryView } from '@renderer/components/LibraryView'
import { PlaylistSidebar } from '@renderer/components/PlaylistSidebar'
import type { PinnedItem } from '@shared/types'
import { isMusicVideoTrack } from '@shared/media'
import { KEYBIND_IDS, normalizeKey } from '@shared/keybinds'
import { buildAlbums, findAlbum } from '@renderer/lib/album'
import type { MetadataActions } from '@renderer/components/Browse'
import { isBrowseSection, type SidebarSelection } from '@renderer/lib/navigation'
import { NowPlaying } from '@renderer/components/NowPlaying'
import { QueuePanel } from '@renderer/components/QueuePanel'
import { BottomBar } from '@renderer/components/BottomBar'
import { LyricsView } from '@renderer/components/LyricsView'
import { LyricsDialog } from '@renderer/components/LyricsDialog'
import { ConfirmDialog } from '@renderer/components/ConfirmDialog'
import { folderName } from '@renderer/lib/format'
import { AddToPlaylistDialog } from '@renderer/components/AddToPlaylistDialog'
import { SettingsView } from '@renderer/components/SettingsView'
import { ShortcutsOverlay } from '@renderer/components/ShortcutsOverlay'
import { UpdateScreen } from '@renderer/components/UpdateScreen'
import { QuickTour } from '@renderer/components/QuickTour'
import {
  EditIcon,
  FullscreenExitIcon,
  FullscreenIcon,
  LyricsImportIcon,
  SearchIcon
} from '@renderer/icons'
import { api } from '@renderer/lib/laguApi'

const QUICK_TOUR_KEY = 'lagu.quick-tour-v1'

export function App() {
  const library = useLibrary()
  const playlists = usePlaylists()
  const { settings, update, reload, loaded } = useSettings()

  const resolve = useCallback((id: string) => library.byId.get(id), [library.byId])
  const player = usePlayer(resolve, settings, update)

  const [selection, setSelection] = useState<SidebarSelection>('now')
  const [queueOpen, setQueueOpen] = useState(false)
  const [removingFolderId, setRemovingFolderId] = useState<string | null>(null)
  const [shortcutsOpen, setShortcutsOpen] = useState(false)
  const [isFullscreen, setIsFullscreen] = useState(false)
  const [barRevealed, setBarRevealed] = useState(false)
  const [zoom, setZoom] = useState(0)
  const [queueWidth, setQueueWidth] = useState(300)
  const [lyricsRevision, setLyricsRevision] = useState(0)
  const [lyricsDialog, setLyricsDialog] = useState(false)
  const [lyricsFetching, setLyricsFetching] = useState(false)
  const [videoOpen, setVideoOpen] = useState(false)
  const [tourOpen, setTourOpen] = useState(false)
  const [browseFocus, setBrowseFocus] = useState<{
    kind: 'album' | 'artist' | 'playlist'
    ref: string
    token: number
  } | null>(null)
  const [browseReset, setBrowseReset] = useState(0)
  const [playlistDialog, setPlaylistDialog] = useState<{
    trackIds: string[]
    createOnly: boolean
  } | null>(null)
  const focusToken = useRef(0)
  const fullscreenBtnRef = useRef<HTMLButtonElement | null>(null)
  const [artworkPalette, setArtworkPalette] = useState<Palette | null>(null)
  const initialisedView = useRef(false)
  const tourChecked = useRef(false)

  const lyricsOpen = settings.showLyrics && Boolean(player.currentTrack)
  const hasMusicVideo = isMusicVideoTrack(player.currentTrack)
  const showVideo = videoOpen && hasMusicVideo

  // Queue visibility is kept in a local state (closed on launch) and mirrored
  // into settings so the Settings switch and the bottom-bar button agree.
  const queueOpenRef = useRef(queueOpen)
  queueOpenRef.current = queueOpen
  const setQueueVisible = useCallback(
    (next: boolean) => {
      setQueueOpen(next)
      update({ showQueue: next })
    },
    [update]
  )
  const queueSyncReady = useRef(false)
  useEffect(() => {
    if (!loaded) return
    if (!queueSyncReady.current) {
      queueSyncReady.current = true
      if (settings.showQueue) update({ showQueue: false })
      return
    }
    setQueueOpen(settings.showQueue)
  }, [loaded, settings.showQueue, update])

  const light = isLightTheme(settings.theme)

  // --- dynamic theming from artwork ----------------------------------------
  const artUrl = useArtwork(player.currentTrack?.id)
  useEffect(() => {
    let cancelled = false
    if (!artUrl) {
      setArtworkPalette(null)
      return
    }
    void extractPalette(artUrl, light).then((result) => {
      if (!cancelled) setArtworkPalette(result)
    })
    return () => {
      cancelled = true
    }
  }, [artUrl, light])

  const palette = useMemo(
    () => resolvePalette(settings.theme, settings.accentMode, settings.accentColor, artworkPalette),
    [settings.theme, settings.accentMode, settings.accentColor, artworkPalette]
  )

  useEffect(() => {
    applyTheme({
      theme: settings.theme,
      radius: settings.radius,
      fontFamily: settings.fontFamily,
      density: settings.density,
      animations: settings.animations,
      performance: settings.performanceMode,
      palette
    })
  }, [
    settings.theme,
    settings.radius,
    settings.fontFamily,
    settings.density,
    settings.animations,
    settings.performanceMode,
    palette
  ])

  // --- zoom ----------------------------------------------------------------
  useEffect(() => {
    if (loaded) setZoom(settings.zoom)
  }, [loaded, settings.zoom])

  useEffect(() => {
    if (loaded) setQueueWidth(Math.max(210, settings.queueWidth))
  }, [loaded, settings.queueWidth])

  const onZoom = useCallback((delta: number) => {
    void api.window.zoom(delta).then(setZoom)
  }, [])

  const onResetZoom = useCallback(() => {
    void api.window.resetZoom().then(setZoom)
  }, [])

  // --- fullscreen ----------------------------------------------------------
  const settingsRef = useRef(settings)
  settingsRef.current = settings

  const toggleFullscreen = useCallback(() => {
    void api.window.toggleFullscreen()
  }, [])

  useEffect(() => {
    return api.window.onFullscreenChange((value) => setIsFullscreen(value))
  }, [])

  // Fullscreen Now Playing: tuck the bottom bar away and reveal it when the
  // pointer approaches the bottom edge of the screen.
  const immersive = isFullscreen && selection === 'now' && settings.fullscreenAutoHide
  useEffect(() => {
    if (!immersive) {
      setBarRevealed(false)
      return
    }
    const onMove = (event: MouseEvent): void => {
      // Keep the bar hidden while the pointer is on the exit-fullscreen button
      // (which sits at the bottom right), so it stays clickable.
      const rect = fullscreenBtnRef.current?.getBoundingClientRect()
      const overExitButton =
        rect != null &&
        event.clientX >= rect.left - 16 &&
        event.clientX <= rect.right + 16 &&
        event.clientY >= rect.top - 16 &&
        event.clientY <= rect.bottom + 16
      if (overExitButton) return
      setBarRevealed(event.clientY >= window.innerHeight - 110)
    }
    window.addEventListener('mousemove', onMove)
    return () => window.removeEventListener('mousemove', onMove)
  }, [immersive])

  // First-run: land on Folders when the library is empty so adding is obvious.
  useEffect(() => {
    if (!loaded || initialisedView.current) return
    initialisedView.current = true
    if (library.folders.length === 0 && library.tracks.length === 0) setSelection('folders')
  }, [loaded, library.folders.length, library.tracks.length])

  // Quick tour on the first launch after install. It is stored locally in the
  // app webview so it appears once even if ~/Lagu already has music.
  useEffect(() => {
    if (!loaded || !library.loaded || tourChecked.current) return
    tourChecked.current = true
    let seen = false
    try {
      seen = localStorage.getItem(QUICK_TOUR_KEY) === '1'
    } catch {
      /* storage unavailable */
    }
    if (!seen) setTourOpen(true)
  }, [loaded, library.loaded])

  const closeTour = useCallback(() => {
    try {
      localStorage.setItem(QUICK_TOUR_KEY, '1')
    } catch {
      /* storage unavailable */
    }
    setTourOpen(false)
  }, [])

  // --- keyboard shortcuts --------------------------------------------------
  const playerRef = useRef(player)
  playerRef.current = player

  useEffect(() => {
    const onKey = (e: KeyboardEvent): void => {
      if (tourOpen) return
      const target = e.target as HTMLElement | null
      if (
        target &&
        (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable)
      ) {
        return
      }
      const mod = e.ctrlKey || e.metaKey

      if (mod) {
        if (e.key === '=' || e.key === '+') {
          e.preventDefault()
          onZoom(1)
        } else if (e.key === '-' || e.key === '_') {
          e.preventDefault()
          onZoom(-1)
        } else if (e.key === '0') {
          e.preventDefault()
          onResetZoom()
        } else if (e.key === ',') {
          e.preventDefault()
          setSelection('settings')
        } else if (e.key === 'ArrowRight') {
          e.preventDefault()
          playerRef.current.next()
        } else if (e.key === 'ArrowLeft') {
          e.preventDefault()
          playerRef.current.prev()
        }
        return
      }

      const p = playerRef.current
      const s = settingsRef.current
      const total = p.currentTrack?.duration || p.duration || 0

      if (e.key === 'Escape') {
        if (shortcutsOpen) setShortcutsOpen(false)
        else if (isFullscreen) toggleFullscreen()
        return
      }

      // Customisable keybindings take priority over the fixed controls.
      const pressed = normalizeKey(e.key)
      const binds = s.keybindings ?? {}
      const action = KEYBIND_IDS.find((id) => binds[id] && normalizeKey(binds[id]) === pressed)
      if (action) {
        if (pressed === ' ') e.preventDefault()
        switch (action) {
          case 'playPause':
            p.toggle()
            break
          case 'nextTrack':
            p.next()
            break
          case 'prevTrack':
            p.prev()
            break
          case 'mute':
            p.toggleMute()
            break
          case 'shuffle':
            p.toggleShuffle()
            break
          case 'repeat':
            p.cycleRepeat()
            break
          case 'lyrics':
            update({ showLyrics: !s.showLyrics })
            break
          case 'queue':
            setQueueVisible(!queueOpenRef.current)
            break
          case 'toggleSidebar':
            setSelection((prev) => (prev === 'now' ? 'library' : 'now'))
            break
          case 'togglePlaylists':
            update({ showPlaylistsSidebar: !s.showPlaylistsSidebar })
            break
          case 'fullscreen':
            toggleFullscreen()
            break
          case 'goNowPlaying':
            setSelection('now')
            break
          case 'goLibrary':
            setSelection('library')
            break
          case 'goAlbums':
            setSelection('albums')
            break
          case 'goArtists':
            setSelection('artists')
            break
          case 'goFolders':
            setSelection('folders')
            break
          case 'shortcuts':
            setShortcutsOpen((v) => !v)
            break
          default:
            break
        }
        return
      }

      // Fixed navigation controls.
      switch (e.key) {
        case 'ArrowRight':
          e.preventDefault()
          p.seek(Math.min(total, engine.currentTime + s.seekStep))
          break
        case 'ArrowLeft':
          e.preventDefault()
          p.seek(Math.max(0, engine.currentTime - s.seekStep))
          break
        case 'ArrowUp':
          e.preventDefault()
          p.setVolume(Math.min(1, s.volume + s.volumeStep / 100))
          break
        case 'ArrowDown':
          e.preventDefault()
          p.setVolume(Math.max(0, s.volume - s.volumeStep / 100))
          break
        default:
          break
      }
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [
    onZoom,
    onResetZoom,
    update,
    toggleFullscreen,
    isFullscreen,
    shortcutsOpen,
    tourOpen,
    setQueueVisible
  ])

  useEffect(() => {
    if (!hasMusicVideo) setVideoOpen(false)
  }, [hasMusicVideo, player.currentTrack?.id])

  const toggleVideo = useCallback(() => {
    if (!hasMusicVideo) return
    if (showVideo) {
      setVideoOpen(false)
      return
    }
    setSelection('now')
    setVideoOpen(true)
  }, [hasMusicVideo, showVideo])

  const setTrackLyricsOffset = useCallback(
    (ms: number | null) => {
      const id = player.currentTrack?.id
      if (id) void api.metadata.setLyricsOffset([id], ms)
    },
    [player.currentTrack?.id]
  )

  const importLyricsFor = useCallback(async () => {
    const id = player.currentTrack?.id
    if (!id) return
    try {
      await api.track.importLyrics(id)
      setLyricsRevision((v) => v + 1)
    } catch {
      /* cancelled or unreadable file */
    }
  }, [player.currentTrack?.id])

  const clearLyricsFor = useCallback(async () => {
    const id = player.currentTrack?.id
    if (!id) return
    try {
      await api.track.clearLyrics(id)
      setLyricsRevision((v) => v + 1)
    } catch {
      /* nothing to clear */
    }
  }, [player.currentTrack?.id])

  const findLyricsOnline = useCallback(() => {
    const id = player.currentTrack?.id
    if (!id) return
    setLyricsFetching(true)
    void api.track
      .autoFetchLyrics(id, true)
      .catch(() => undefined)
      .finally(() => {
        setLyricsFetching(false)
        setLyricsRevision((v) => v + 1)
      })
  }, [player.currentTrack?.id])

  const lyricsActions = useMemo(
    () => (
      <>
        <button
          type="button"
          className="lyrics-tool"
          onClick={findLyricsOnline}
          disabled={lyricsFetching || !player.currentTrack}
        >
          <SearchIcon size={15} />
          {lyricsFetching ? 'Searching…' : 'Find lyrics online'}
        </button>
        <button
          type="button"
          className="lyrics-tool"
          onClick={() => void importLyricsFor()}
          disabled={!player.currentTrack}
        >
          <LyricsImportIcon size={15} /> Upload .lrc
        </button>
        <button
          type="button"
          className="lyrics-tool"
          onClick={() => setLyricsDialog(true)}
          disabled={!player.currentTrack}
        >
          <EditIcon size={15} /> Timing &amp; options
        </button>
      </>
    ),
    [findLyricsOnline, importLyricsFor, lyricsFetching, player.currentTrack]
  )

  const lyricsSlot = useMemo(
    () => (
      <LyricsView
        trackId={player.currentTrack?.id ?? null}
        offset={player.currentTrack?.lyricsOffset ?? settings.lyricsOffset}
        revision={lyricsRevision}
        autoScroll={settings.lyricsAutoScroll}
        onSeek={(seconds) => {
          const total = player.duration || player.currentTrack?.duration || 0
          player.seek(total > 0 ? Math.min(seconds, total) : seconds)
        }}
        actions={lyricsActions}
      />
    ),
    [
      player.seek,
      player.duration,
      player.currentTrack?.id,
      player.currentTrack?.lyricsOffset,
      player.currentTrack?.duration,
      settings.lyricsOffset,
      settings.lyricsAutoScroll,
      lyricsRevision,
      lyricsActions
    ]
  )

  const openArtistView = useCallback((name: string) => {
    setSelection('artists')
    setBrowseFocus({ kind: 'artist', ref: name, token: ++focusToken.current })
  }, [])

  const openAlbumView = useCallback((key: string) => {
    setSelection('albums')
    setBrowseFocus({ kind: 'album', ref: key, token: ++focusToken.current })
  }, [])

  const openPlaylistView = useCallback((id: string) => {
    setSelection('playlists')
    setBrowseFocus({ kind: 'playlist', ref: id, token: ++focusToken.current })
  }, [])

  const activatePin = useCallback(
    (pin: PinnedItem) => {
      if (pin.kind === 'track') {
        const track = library.byId.get(pin.ref)
        if (track) player.playTrack(track)
        return
      }
      if (pin.kind === 'album') {
        const list = findAlbum(buildAlbums(library.tracks), pin.ref)?.tracks ?? []
        openAlbumView(pin.ref)
        // Don't hijack playback if something is already playing.
        if (!player.playing && list.length > 0) player.playContext(list, 0)
        return
      }
      if (pin.kind === 'playlist') {
        openPlaylistView(pin.ref)
        return
      }
      const list = library.tracks.filter((t) => (t.albumArtist || t.artist) === pin.ref)
      openArtistView(pin.ref)
      if (!player.playing && list.length > 0) player.playContext(list, 0)
    },
    [library, player, openAlbumView, openPlaylistView, openArtistView]
  )

  const reorderPins = useCallback(
    (from: number, to: number) => {
      const current = library.pinned
      if (from === to || from < 0 || to < 0 || from >= current.length || to >= current.length) {
        return
      }
      const next = [...current]
      const [moved] = next.splice(from, 1)
      next.splice(to, 0, moved)
      void library.setPinned(next)
    },
    [library]
  )

  const unpin = useCallback(
    (id: string) => {
      void library.setPinned(library.pinned.filter((pin) => pin.id !== id))
    },
    [library]
  )

  const selectSection = useCallback((sel: SidebarSelection) => {
    setSelection(sel)
    if (
      sel === 'library' ||
      sel === 'albums' ||
      sel === 'artists' ||
      sel === 'playlists' ||
      sel === 'folders'
    ) {
      setBrowseFocus(null)
      setBrowseReset((n) => n + 1)
    }
  }, [])

  const meta = useMemo<MetadataActions>(
    () => ({
      update: (ids, patch) => void api.metadata.update(ids, patch),
      setCover: (ids) => void api.metadata.setCover(ids),
      clear: (ids) => void api.metadata.clear(ids),
      fetchCover: (ids) => void api.metadata.fetchCover(ids),
      discover: (ids) => void api.metadata.discover(ids),
      remove: (ids) => void library.removeTracks(ids),
      trash: (ids) => void library.trashTracks(ids),
      importLyrics: async (trackId) => {
        await api.track.importLyrics(trackId)
        setLyricsRevision((v) => v + 1)
      },
      clearLyrics: async (trackId) => {
        await api.track.clearLyrics(trackId)
        setLyricsRevision((v) => v + 1)
      },
      setLyricsOffset: (trackId, ms) => void api.metadata.setLyricsOffset([trackId], ms),
      pin: (item) => {
        const id = `${item.kind}:${item.ref}`
        if (library.pinned.some((p) => p.id === id)) return
        void library.setPinned([...library.pinned, { ...item, id }])
      },
      addToPlaylist: (trackIds) => setPlaylistDialog({ trackIds, createOnly: false }),
      defaultLyricsOffset: settings.lyricsOffset,
      online: settings.fetchArtworkOnline,
      metadataOnline: settings.discoverMetadataOnline
    }),
    [settings.fetchArtworkOnline, settings.discoverMetadataOnline, settings.lyricsOffset, library]
  )

  // --- auto-fetch lyrics online when a track has none (opt-in) --------------
  useEffect(() => {
    if (!settings.autoLyrics) return
    const id = player.currentTrack?.id
    if (!id) return
    let cancelled = false
    void api.track.autoFetchLyrics(id).then(() => {
      if (!cancelled) setLyricsRevision((v) => v + 1)
    })
    return () => {
      cancelled = true
    }
  }, [player.currentTrack?.id, settings.autoLyrics])

  // --- open files handed to us by the OS (default audio app) ----------------
  useEffect(() => {
    return api.events.onOpenFiles((paths) => {
      void api.library.openFile(paths).then((opened) => {
        if (opened.length > 0) playerRef.current.playContext(opened, 0)
      })
    })
  }, [])

  const removingFolder = removingFolderId
    ? library.folders.find((f) => f.id === removingFolderId) ?? null
    : null
  const removingFolderTracks = removingFolder
    ? library.tracks.filter((t) => t.folder === removingFolder.path).length
    : 0

  const className = [
    'app',
    'app--redesign',
    settings.showTrackNumbers ? '' : 'app--no-track-numbers',
    settings.showTrackArtwork ? '' : 'app--no-track-art',
    settings.progressStyle === 'solid' ? 'app--solid-progress' : '',
    settings.lyricsAlign === 'left' ? 'app--lyrics-left' : '',
    isFullscreen && showVideo && selection === 'now' ? 'app--video-fullscreen' : '',
    immersive ? 'app--immersive' : '',
    immersive && !barRevealed ? 'app--bar-hidden' : ''
  ]
    .filter(Boolean)
    .join(' ')

  const progressTrackHeight =
    settings.progressThickness === 'thin'
      ? '8px'
      : settings.progressThickness === 'thick'
        ? '17px'
        : '12.5px'
  const appStyle = {
    '--lyrics-size': `${settings.lyricsFontSize}px`,
    '--queue-offset': queueOpen ? `${queueWidth}px` : '0px',
    '--progress-track-height': progressTrackHeight
  } as CSSProperties
  const browse = isBrowseSection(selection)
  const showPlaylistSidebar = settings.showPlaylistsSidebar
  const activePlaylistId =
    selection === 'playlists' && browseFocus?.kind === 'playlist' ? browseFocus.ref : null

  return (
    <div className={className} style={appStyle}>
      <TopBar
        selection={selection}
        onNowPlaying={() => setSelection('now')}
        onSettings={() => setSelection('settings')}
        onLibrary={() => selectSection('library')}
        tracks={library.tracks}
        playlists={playlists.playlists}
        onPlayTrack={(track) => player.playTrack(track)}
        onOpenAlbum={openAlbumView}
        onOpenArtist={openArtistView}
        onOpenPlaylist={openPlaylistView}
      />

      <div className="workspace">
        {showPlaylistSidebar && (
          <PlaylistSidebar
            pins={library.pinned}
            playlists={playlists.playlists}
            byId={library.byId}
            activeId={activePlaylistId}
            onOpen={openPlaylistView}
            onActivatePin={activatePin}
            onReorderPins={reorderPins}
            onUnpin={unpin}
          />
        )}
        <main className="main">
          {selection === 'now' && (
            <NowPlaying
              track={player.currentTrack}
              playing={player.playing}
              error={player.error}
              showVisualizer={settings.visualizer}
              visualizerStyle={settings.visualizerStyle}
              visualizerBars={settings.visualizerBars}
              showLyrics={lyricsOpen}
              showVideo={showVideo}
              disc={settings.nowPlayingDisc}
              coverShape={settings.coverShape}
              colors={palette.colors}
              lyricsSlot={lyricsSlot}
              onOpenArtist={(name) => {
                openArtistView(name)
              }}
              onToggle={player.toggle}
            />
          )}

          {selection === 'settings' && (
            <SettingsView
              settings={settings}
              update={update}
              zoom={zoom}
              onZoom={onZoom}
              onResetZoom={onResetZoom}
              onOpenShortcuts={() => setShortcutsOpen(true)}
              trackCount={library.tracks.length}
              artworkProgress={library.artworkProgress}
              onFetchMissingArtwork={() => void library.fetchMissingArtwork()}
              discoveryProgress={library.discoveryProgress}
              onFetchMissingMetadata={() => void library.fetchMissingMetadata()}
              hiddenCount={library.hiddenCount}
              onRestoreHidden={() => void library.restoreHidden()}
              onResetSettings={async () => {
                await api.settings.reset()
                await reload()
              }}
            />
          )}

          {browse && (
            <LibraryView
              resetKey={browseReset}
              section={selection}
              onSectionChange={selectSection}
              tracks={library.tracks}
              byId={library.byId}
              playlists={playlists.playlists}
              folders={library.folders}
              scanning={library.scanning}
              progress={library.progress}
              unsupported={library.unsupported}
              currentTrackId={player.currentTrack?.id ?? null}
              playing={player.playing}
              onToggle={player.toggle}
              onPlayContext={player.playContext}
              onPlayNext={player.playNext}
              onAddToQueue={player.addToQueue}
              onFindCover={
                settings.fetchArtworkOnline
                  ? (track) => void library.fetchArtwork(track.id)
                  : undefined
              }
              onAddFolder={() => void library.addFolder()}
              onRescan={() => void library.rescan()}
              onRemoveFolder={setRemovingFolderId}
              onCreatePlaylist={() => setPlaylistDialog({ trackIds: [], createOnly: true })}
              onRenamePlaylist={(id, name) => playlists.rename(id, name)}
              onDeletePlaylist={(id) => {
                playlists.remove(id)
                if (browseFocus?.kind === 'playlist' && browseFocus.ref === id) setBrowseFocus(null)
              }}
              onRemoveFromPlaylist={(id, trackId) => playlists.removeTrack(id, trackId)}
              onSetPlaylistCover={(id) => {
                void api.playlists.setCover(id).then((file) => {
                  if (file) playlists.setCover(id, file)
                })
              }}
              onRemovePlaylistCover={(id) => playlists.setCover(id, undefined)}
              meta={meta}
              vinylAlbums={settings.vinylAlbums}
              albumSort={settings.albumSort}
              albumSortDesc={settings.albumSortDesc}
              onSortChange={(albumSort, albumSortDesc) => update({ albumSort, albumSortDesc })}
              focus={browseFocus}
            />
          )}

          {settings.showFullscreenButton && (
            <button
              ref={fullscreenBtnRef}
              type="button"
              className="player-fullscreen"
              title={
                showVideo
                  ? isFullscreen
                    ? 'Exit video fullscreen (F)'
                    : 'Fullscreen video (F)'
                  : isFullscreen
                    ? 'Exit fullscreen (F)'
                    : 'Fullscreen (F)'
              }
              aria-label={
                showVideo
                  ? isFullscreen
                    ? 'Exit video fullscreen'
                    : 'Fullscreen video'
                  : isFullscreen
                    ? 'Exit fullscreen'
                    : 'Fullscreen'
              }
              onClick={toggleFullscreen}
            >
              {isFullscreen ? <FullscreenExitIcon size={26} /> : <FullscreenIcon size={26} />}
            </button>
          )}
        </main>

        {queueOpen && (
          <QueuePanel
            queue={player.queue}
            resolve={resolve}
            width={queueWidth}
            mode={settings.queueMode === 'compact' ? 'compact' : 'normal'}
            onResize={setQueueWidth}
            onResizeEnd={(w) => update({ queueWidth: w })}
            onJump={player.jumpTo}
            onRemove={player.removeFromQueue}
            onMove={player.moveInQueue}
          />
        )}
      </div>

      <BottomBar
        track={player.currentTrack}
        playing={player.playing}
        duration={player.duration}
        volume={settings.volume}
        muted={settings.muted}
        shuffle={settings.shuffle}
        repeat={settings.repeat}
        queueOpen={queueOpen}
        lyricsOpen={lyricsOpen}
        videoAvailable={hasMusicVideo}
        videoOpen={showVideo}
        onToggle={player.toggle}
        onNext={player.next}
        onPrev={player.prev}
        onToggleShuffle={player.toggleShuffle}
        onCycleRepeat={player.cycleRepeat}
        onSeek={player.seek}
        onSetVolume={player.setVolume}
        onToggleMute={player.toggleMute}
        onToggleQueue={() => setQueueVisible(!queueOpen)}
        onToggleLyrics={() => update({ showLyrics: !settings.showLyrics })}
        onToggleVideo={toggleVideo}
      />

      {removingFolder && (
        <ConfirmDialog
          title="Remove folder?"
          confirmLabel="Remove folder"
          danger
          message={
            <>
              Remove <strong>{folderName(removingFolder.path)}</strong> from your library?{' '}
              {removingFolderTracks === 0
                ? 'It has no tracks in Lagu.'
                : `Its ${removingFolderTracks} track${
                    removingFolderTracks === 1 ? '' : 's'
                  } will be removed from Lagu.`}{' '}
              The files stay on disk, and you can add the folder again later.
            </>
          }
          onConfirm={() => void library.removeFolder(removingFolder.id)}
          onClose={() => setRemovingFolderId(null)}
        />
      )}

      {playlistDialog && (
        <AddToPlaylistDialog
          playlists={playlists.playlists}
          trackCount={playlistDialog.trackIds.length}
          createOnly={playlistDialog.createOnly}
          onAdd={(id) => {
            playlists.addTracks(id, playlistDialog.trackIds)
            setPlaylistDialog(null)
          }}
          onCreate={(name) => {
            const playlist = playlists.create(name, playlistDialog.trackIds)
            setPlaylistDialog(null)
            setSelection('playlists')
            setBrowseFocus({ kind: 'playlist', ref: playlist.id, token: ++focusToken.current })
          }}
          onClose={() => setPlaylistDialog(null)}
        />
      )}

      {shortcutsOpen && (
        <ShortcutsOverlay onClose={() => setShortcutsOpen(false)} bindings={settings.keybindings} />
      )}

      <UpdateScreen />
      {tourOpen && <QuickTour onClose={closeTour} />}

      {lyricsDialog && player.currentTrack && (
        <LyricsDialog
          trackId={player.currentTrack.id}
          trackOffset={player.currentTrack.lyricsOffset ?? null}
          defaultOffset={settings.lyricsOffset}
          onImport={importLyricsFor}
          onClear={clearLyricsFor}
          onSetOffset={setTrackLyricsOffset}
          onClose={() => setLyricsDialog(false)}
        />
      )}
    </div>
  )
}
