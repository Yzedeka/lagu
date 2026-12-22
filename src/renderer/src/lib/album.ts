import type { AlbumSort, Track } from '@shared/types'
import { decodeOutput, encodeField, wasmCore, withInput } from '@renderer/wasm/laguCore'

export interface Album {
  key: string
  name: string
  artist: string
  year?: number
  tracks: Track[]
  duration: number
  addedAt: number
}

export interface ArtistGroup {
  name: string
  albums: Album[]
  /** Every track on this artist's albums. */
  tracks: Track[]
  trackCount: number
}

interface FolderGroup {
  path: string
  trackCount: number
  duration: number
}

interface CoreAlbum {
  key: string
  name: string
  artist: string
  year: number | null
  trackIndices: number[]
  duration: number
  addedAt: number
}

interface CoreArtists {
  albums: CoreAlbum[]
  artists: { name: string; albumIndices: number[]; trackCount: number }[]
}

const SORT_CODES: Record<AlbumSort, number> = {
  artist: 0,
  name: 1,
  year: 2,
  added: 3,
  tracks: 4
}

function coreTrack(track: Track): string {
  return [
    encodeField(track.locator),
    encodeField(track.title),
    encodeField(track.album),
    encodeField(track.albumArtist || ''),
    encodeField(track.artist),
    encodeField(track.trackNo == null ? '' : String(track.trackNo)),
    encodeField(track.discNo == null ? '' : String(track.discNo)),
    encodeField(track.year == null ? '' : String(track.year)),
    encodeField(track.duration == null ? '' : String(track.duration)),
    encodeField(String(track.addedAt ?? 0)),
    encodeField(track.folder || '')
  ].join('\t')
}

function trackLines(tracks: Track[]): string {
  return tracks.map(coreTrack).join('\n')
}

const UNKNOWN_ALBUM = 'Unknown Album'

function hasAlbumName(name: string): boolean {
  const trimmed = name.trim()
  return trimmed.length > 0 && trimmed.toLowerCase() !== UNKNOWN_ALBUM.toLowerCase()
}

function rehydrateAlbum(raw: CoreAlbum, tracks: Track[]): Album {
  return {
    key: raw.key,
    name: raw.name,
    artist: raw.artist,
    year: raw.year ?? undefined,
    tracks: raw.trackIndices.map((i) => tracks[i]).filter((t): t is Track => Boolean(t)),
    duration: raw.duration,
    addedAt: raw.addedAt
  }
}

/** Album key from a single track's tags. */
function albumKeyOf(track: Track): string {
  const line = coreTrack(track)
  return withInput(line, (ptr, len) => JSON.parse(decodeOutput(wasmCore.album_key_of(ptr, len))))
}

export function buildAlbums(tracks: Track[]): Album[] {
  const input = trackLines(tracks)
  const raw = withInput(input, (ptr, len) =>
    JSON.parse(decodeOutput(wasmCore.build_albums(ptr, len)))
  ) as CoreAlbum[]
  return raw
    .map((album) => rehydrateAlbum(album, tracks))
    .filter((album) => hasAlbumName(album.name))
}

/**
 * Find an album by key. Also accepts the per-track key that pins saved before
 * albums with several artists were merged.
 */
export function findAlbum(albums: Album[], ref: string): Album | null {
  return (
    albums.find((a) => a.key === ref) ??
    albums.find((a) => a.tracks.some((t) => albumKeyOf(t) === ref)) ??
    null
  )
}

export function sortAlbums(albums: Album[], sort: AlbumSort, desc: boolean): Album[] {
  if (albums.length === 0) return []
  const input = albums
    .map((a) =>
      [
        encodeField(a.key),
        encodeField(a.name),
        encodeField(a.artist),
        encodeField(a.year == null ? '' : String(a.year)),
        encodeField(String(a.addedAt)),
        encodeField(String(a.tracks.length))
      ].join('\t')
    )
    .join('\n')
  const sortCode = SORT_CODES[sort] ?? SORT_CODES.artist
  const keys = withInput(input, (ptr, len) =>
    JSON.parse(decodeOutput(wasmCore.sort_albums(ptr, len, sortCode, desc ? 1 : 0)))
  ) as string[]
  const byKey = new Map(albums.map((album) => [album.key, album]))
  return keys.map((key) => byKey.get(key)).filter((album): album is Album => Boolean(album))
}

export function buildArtists(tracks: Track[]): ArtistGroup[] {
  const input = trackLines(tracks)
  const raw = withInput(input, (ptr, len) =>
    JSON.parse(decodeOutput(wasmCore.build_artists(ptr, len)))
  ) as CoreArtists
  const albums = raw.albums.map((album) => rehydrateAlbum(album, tracks))
  return raw.artists.map((group) => {
    const allAlbums = group.albumIndices
      .map((i) => albums[i])
      .filter((album): album is Album => Boolean(album))
    return {
      name: group.name,
      // Albums without a real title stay available for the track list, but are
      // not shown as album cards in the artist's Albums tab.
      albums: allAlbums.filter((album) => hasAlbumName(album.name)),
      tracks: allAlbums.flatMap((album) => album.tracks),
      trackCount: group.trackCount
    }
  })
}

export function buildFolders(tracks: Track[]): FolderGroup[] {
  const input = trackLines(tracks)
  return withInput(input, (ptr, len) =>
    JSON.parse(decodeOutput(wasmCore.build_folders(ptr, len)))
  ) as FolderGroup[]
}
