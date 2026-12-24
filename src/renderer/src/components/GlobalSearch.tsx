import { useEffect, useMemo, useRef, useState } from 'react'
import type { Playlist, Track } from '@shared/types'
import { buildAlbums, buildArtists, type Album, type ArtistGroup } from '@renderer/lib/album'
import { AlbumArt } from './AlbumArt'
import { CloseIcon, SearchIcon } from '@renderer/icons'

interface GlobalSearchProps {
  tracks: Track[]
  playlists: Playlist[]
  onPlayTrack: (track: Track) => void
  onOpenAlbum: (albumKey: string) => void
  onOpenArtist: (name: string) => void
  onOpenPlaylist: (id: string) => void
}

function artworkTrackId(album: Album): string | undefined {
  return (album.tracks.find((t) => t.hasArtwork) ?? album.tracks[0])?.id
}

/**
 * Morphing search control: the closed circle grows into a full search field,
 * and live results appear beneath as you type.
 */
export function GlobalSearch({
  tracks,
  playlists,
  onPlayTrack,
  onOpenAlbum,
  onOpenArtist,
  onOpenPlaylist
}: GlobalSearchProps) {
  const [open, setOpen] = useState(false)
  const [query, setQuery] = useState('')
  const rootRef = useRef<HTMLDivElement | null>(null)
  const inputRef = useRef<HTMLInputElement | null>(null)

  useEffect(() => {
    if (open) inputRef.current?.focus()
    else inputRef.current?.blur()
  }, [open])

  useEffect(() => {
    if (!open) return
    const onPointerDown = (event: PointerEvent): void => {
      if (!rootRef.current?.contains(event.target as Node)) setOpen(false)
    }
    document.addEventListener('pointerdown', onPointerDown)
    return () => document.removeEventListener('pointerdown', onPointerDown)
  }, [open])

  const needle = query.trim().toLowerCase()

  const albums = useMemo(() => buildAlbums(tracks), [tracks])
  const artists = useMemo(() => buildArtists(tracks), [tracks])

  const foundTracks = useMemo(() => {
    if (!needle) return []
    return tracks
      .filter(
        (t) =>
          t.title.toLowerCase().includes(needle) ||
          t.artist.toLowerCase().includes(needle) ||
          t.album.toLowerCase().includes(needle)
      )
      .slice(0, 6)
  }, [tracks, needle])

  const foundAlbums = useMemo(() => {
    if (!needle) return []
    return albums
      .filter(
        (a) => a.name.toLowerCase().includes(needle) || a.artist.toLowerCase().includes(needle)
      )
      .slice(0, 3)
  }, [albums, needle])

  const foundArtists = useMemo(() => {
    if (!needle) return []
    return artists.filter((a) => a.name.toLowerCase().includes(needle)).slice(0, 3)
  }, [artists, needle])

  const foundPlaylists = useMemo(() => {
    if (!needle) return []
    return playlists.filter((p) => p.name.toLowerCase().includes(needle)).slice(0, 3)
  }, [playlists, needle])

  const artistArt = (artist: ArtistGroup): string | undefined =>
    (artist.tracks.find((t) => t.hasArtwork) ?? artist.tracks[0])?.id

  const playlistArt = (playlist: Playlist): string | undefined => {
    const list = tracks.filter((t) => playlist.trackIds.includes(t.id))
    return (list.find((t) => t.hasArtwork) ?? list[0])?.id
  }

  const total = foundTracks.length + foundAlbums.length + foundArtists.length + foundPlaylists.length
  const close = (): void => {
    setOpen(false)
    setQuery('')
  }

  return (
    <div
      ref={rootRef}
      className={`global-search ${open ? 'is-open' : ''}`}
      data-tour="search"
    >
      <div
        className="global-search__pill"
        role="search"
        onClick={() => {
          if (!open) setOpen(true)
        }}
      >
        <button
          type="button"
          className="global-search__icon-btn"
          title="Search"
          aria-label="Search"
          aria-expanded={open}
          onClick={(event) => {
            event.stopPropagation()
            if (!open) setOpen(true)
            else inputRef.current?.focus()
          }}
        >
          <SearchIcon size={22} />
        </button>
        <input
          ref={inputRef}
          className="global-search__input"
          type="text"
          value={query}
          placeholder="Search songs, albums, artists…"
          spellCheck={false}
          tabIndex={open ? 0 : -1}
          aria-hidden={!open}
          onChange={(event) => setQuery(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === 'Escape') {
              event.preventDefault()
              event.stopPropagation()
              close()
            } else if (event.key === 'Enter') {
              if (foundTracks[0]) {
                onPlayTrack(foundTracks[0])
                close()
              } else if (foundAlbums[0]) {
                onOpenAlbum(foundAlbums[0].key)
                close()
              } else if (foundArtists[0]) {
                onOpenArtist(foundArtists[0].name)
                close()
              } else if (foundPlaylists[0]) {
                onOpenPlaylist(foundPlaylists[0].id)
                close()
              }
            }
          }}
        />
        {open && query && (
          <button
            type="button"
            className="global-search__clear"
            title="Clear"
            aria-label="Clear search"
            onClick={(event) => {
              event.stopPropagation()
              setQuery('')
              inputRef.current?.focus()
            }}
          >
            <CloseIcon size={15} />
          </button>
        )}
      </div>

      {open && needle && (
        <div className="global-search__results" role="listbox" aria-label="Search results">
          {total === 0 && (
            <div className="global-search__empty">No matches for “{query.trim()}”.</div>
          )}

          {foundTracks.length > 0 && <div className="global-search__label">Songs</div>}
          {foundTracks.map((track) => (
            <button
              key={`t-${track.id}`}
              type="button"
              className="global-search__row"
              onMouseDown={(event) => event.preventDefault()}
              onClick={() => {
                onPlayTrack(track)
                close()
              }}
            >
              <AlbumArt trackId={track.id} className="global-search__thumb" iconSize={16} />
              <span className="global-search__main">
                <span className="global-search__title">{track.title}</span>
                <span className="global-search__sub">{track.artist}</span>
              </span>
            </button>
          ))}

          {foundAlbums.length > 0 && <div className="global-search__label">Albums</div>}
          {foundAlbums.map((album) => (
            <button
              key={`al-${album.key}`}
              type="button"
              className="global-search__row"
              onMouseDown={(event) => event.preventDefault()}
              onClick={() => {
                onOpenAlbum(album.key)
                close()
              }}
            >
              <AlbumArt trackId={artworkTrackId(album)} className="global-search__thumb" iconSize={16} />
              <span className="global-search__main">
                <span className="global-search__title">{album.name}</span>
                <span className="global-search__sub">{album.artist}</span>
              </span>
            </button>
          ))}

          {foundArtists.length > 0 && <div className="global-search__label">Artists</div>}
          {foundArtists.map((artist) => (
            <button
              key={`a-${artist.name}`}
              type="button"
              className="global-search__row"
              onMouseDown={(event) => event.preventDefault()}
              onClick={() => {
                onOpenArtist(artist.name)
                close()
              }}
            >
              <AlbumArt
                trackId={artistArt(artist)}
                className="global-search__thumb global-search__thumb--round"
                iconSize={16}
              />
              <span className="global-search__main">
                <span className="global-search__title">{artist.name}</span>
                <span className="global-search__sub">
                  {artist.trackCount} track{artist.trackCount === 1 ? '' : 's'}
                </span>
              </span>
            </button>
          ))}

          {foundPlaylists.length > 0 && <div className="global-search__label">Playlists</div>}
          {foundPlaylists.map((playlist) => (
            <button
              key={`p-${playlist.id}`}
              type="button"
              className="global-search__row"
              onMouseDown={(event) => event.preventDefault()}
              onClick={() => {
                onOpenPlaylist(playlist.id)
                close()
              }}
            >
              <AlbumArt
                trackId={playlistArt(playlist)}
                className="global-search__thumb"
                iconSize={16}
              />
              <span className="global-search__main">
                <span className="global-search__title">{playlist.name}</span>
                <span className="global-search__sub">
                  {playlist.trackIds.length} track{playlist.trackIds.length === 1 ? '' : 's'}
                </span>
              </span>
            </button>
          ))}
        </div>
      )}
    </div>
  )
}
