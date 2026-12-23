// Smoke tests for the prebuilt Rust/WASM core (no browser or Rust toolchain needed).
import { readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const wasmPath = fileURLToPath(new URL('../src/renderer/src/wasm/lagu_core.wasm', import.meta.url))
const bytes = readFileSync(wasmPath)
const { instance } = await WebAssembly.instantiate(bytes, {})
const core = instance.exports
const encoder = new TextEncoder()
const decoder = new TextDecoder()

function withInput(text, fn) {
  const input = encoder.encode(text)
  const ptr = core.alloc(Math.max(1, input.length))
  if (input.length > 0) new Uint8Array(core.memory.buffer, ptr, input.length).set(input)
  try {
    return fn(ptr, input.length)
  } finally {
    core.dealloc(ptr, input.length)
  }
}

function out(ptr) {
  return decoder.decode(new Uint8Array(core.memory.buffer, ptr, core.out_len()))
}

function assert(condition, message) {
  if (!condition) throw new Error(`FAIL: ${message}`)
}

const encodeList = (items) => items.map(encodeURIComponent).join('\n')
const readJson = (text, fn) => JSON.parse(withInput(text, fn))

// --- Visualizer gradient sampling -----------------------------------------
const viz = readJson(encodeList(['#000000', '#ffffff']), (p, l) =>
  out(core.visualizer_colors(p, l, 3))
)
assert(
  JSON.stringify(viz) ===
    JSON.stringify(['rgb(0, 0, 0)', 'rgb(128, 128, 128)', 'rgb(255, 255, 255)']),
  `two-stop gradient: ${JSON.stringify(viz)}`
)
const fallback = readJson('', (p, l) => out(core.visualizer_colors(p, l, 2)))
assert(
  JSON.stringify(fallback) ===
    JSON.stringify(['rgb(125, 151, 184)', 'rgb(125, 151, 184)']),
  'fallback gradient'
)
const single = readJson(encodeList(['#b18cff']), (p, l) => out(core.visualizer_colors(p, l, 2)))
assert(
  JSON.stringify(single) === JSON.stringify(['rgb(177, 140, 255)', 'rgb(177, 140, 255)']),
  'single-stop gradient'
)
const endpoints = readJson(
  encodeList(['not-a-colour', '#000000', '#ff0000', '#0000ff', '#00ff00']),
  (p, l) => out(core.visualizer_colors(p, l, 4))
)
assert(
  endpoints[0] === 'rgb(0, 0, 0)' && endpoints[3] === 'rgb(0, 255, 0)',
  `gradient endpoints: ${JSON.stringify(endpoints)}`
)
assert(
  readJson('', (p, l) => out(core.visualizer_colors(p, l, 0))).length === 0,
  'zero-count gradient'
)

// --- Tracks -> albums / artists / folders ---------------------------------
// Fields: locator, title, album, albumArtist, artist, trackNo, discNo, year, duration, addedAt, folder
const trackLine = (locator, title, artist, album) =>
  [locator, title, album, artist, artist, '1', '', '2020', '200', '1', '/music']
    .map(encodeURIComponent)
    .join('\t')
const tracks = [
  trackLine('/music/a.mp3', 'One', 'Artist A', 'Record'),
  trackLine('/music/b.mp3', 'Two', 'Artist A feat. Guest', 'Record')
].join('\n')

const albums = readJson(tracks, (p, l) => out(core.build_albums(p, l)))
assert(albums.length === 1, `album count: ${albums.length}`)
assert(
  albums[0].artist === 'Artist A' && JSON.stringify(albums[0].trackIndices) === '[0,1]',
  `album merge: ${JSON.stringify(albums[0])}`
)
assert(albums[0].duration === 400, `album duration: ${albums[0].duration}`)

const withLoose = `${tracks}\n${trackLine('/music/loose.mp3', 'Loose', 'Artist B', 'Unknown Album')}`
const namedAlbums = readJson(withLoose, (p, l) => out(core.build_albums(p, l)))
assert(
  namedAlbums.length === 1 && namedAlbums[0].name === 'Record',
  `unknown albums are hidden: ${JSON.stringify(namedAlbums.map((a) => a.name))}`
)
const looseArtists = readJson(withLoose, (p, l) => out(core.build_artists(p, l)))
assert(
  looseArtists.artists.length === 2 &&
    looseArtists.artists.some((a) => a.name === 'Artist B' && a.trackCount === 1),
  'artist grouping keeps tracks without an album'
)

const artists = readJson(tracks, (p, l) => out(core.build_artists(p, l)))
assert(
  artists.artists.length === 1 && artists.artists[0].trackCount === 2,
  'artist grouping'
)

const folders = readJson(tracks, (p, l) => out(core.build_folders(p, l)))
assert(
  folders.length === 1 && folders[0].path === '/music' && folders[0].trackCount === 2,
  'folder grouping'
)

const key = readJson(
  trackLine('C:\\Music\\Artist\\Album\\CD1\\a.mp3', 'One', 'Artist A', 'Record'),
  (p, l) => out(core.album_key_of(p, l))
)
assert(typeof key === 'string' && key.includes('Artist A'), `album key: ${key}`)

// --- Queue helpers --------------------------------------------------------
const shuffled = readJson(encodeList(['a', 'b', 'c']), (p, l) =>
  out(core.shuffle_items(p, l, 42))
)
assert(
  shuffled.length === 3 && ['a', 'b', 'c'].every((id) => shuffled.includes(id)),
  'shuffle preserves items'
)
const orderText = encodeList(['c', 'a', 'b'])
const originalText = encodeList(['a', 'b', 'c'])
const restored = withInput(orderText, (orderPtr, orderLen) =>
  withInput(originalText, (originalPtr, originalLen) =>
    JSON.parse(out(core.unshuffle_order(orderPtr, orderLen, originalPtr, originalLen)))
  )
)
assert(
  JSON.stringify(restored) === JSON.stringify(['a', 'b', 'c']),
  `unshuffle: ${JSON.stringify(restored)}`
)

// --- Palette --------------------------------------------------------------
const palette = readJson(encodeURIComponent('#7d97b8'), (p, l) =>
  out(core.palette_from_color(p, l, 0))
)
assert(palette.accent === '#7d97b8', `palette accent: ${palette.accent}`)

// --- Online metadata discovery --------------------------------------------
const discoveryPlan = (track) =>
  readJson(JSON.stringify(track), (p, l) => out(core.discovery_plan(p, l)))
const discoveryEvaluate = (track, sources, overwrite = false) =>
  readJson(JSON.stringify({ track, overwrite, sources }), (p, l) =>
    out(core.discovery_evaluate(p, l))
  )

const itunesDreams = {
  resultCount: 4,
  results: [
    {
      wrapperType: 'track',
      kind: 'song',
      trackId: 1,
      trackName: 'Dreams',
      artistName: 'Fleetwood Mac',
      collectionName: 'Greatest Hits',
      releaseDate: '1987-04-14T07:00:00Z',
      trackTimeMillis: 254453,
      primaryGenreName: 'Rock',
      trackNumber: 9,
      discNumber: 1
    },
    {
      wrapperType: 'track',
      kind: 'song',
      trackId: 2,
      trackName: 'Dreams',
      artistName: 'The Cranberries',
      collectionName: 'Roses',
      releaseDate: '2012-02-22T12:00:00Z',
      trackTimeMillis: 275013,
      primaryGenreName: 'Rock',
      trackNumber: 12,
      discNumber: 1
    },
    {
      wrapperType: 'track',
      kind: 'song',
      trackId: 3,
      trackName: 'Dreams (2004 Remaster)',
      artistName: 'Fleetwood Mac',
      collectionName: 'Rumours (Super Deluxe)',
      releaseDate: '1977-02-04T08:00:00Z',
      trackTimeMillis: 257000,
      primaryGenreName: 'Rock',
      trackNumber: 2,
      discNumber: 1
    },
    {
      wrapperType: 'track',
      kind: 'song',
      trackId: 4,
      trackName: 'Dreams (Will Come Alive)',
      artistName: '2 Brothers On The 4th Floor',
      collectionName: 'Dreams',
      releaseDate: '1994-01-01T00:00:00Z',
      trackTimeMillis: 264000,
      primaryGenreName: 'Dance',
      trackNumber: 1,
      discNumber: 1
    }
  ]
}
const deezerDreams = {
  data: [
    {
      id: 63480987,
      title: 'Dreams (2004 Remaster)',
      duration: 257,
      rank: 907653,
      artist: { name: 'Fleetwood Mac' },
      album: { id: 6237061, title: 'Rumours' }
    },
    {
      id: 1176439,
      title: 'Dreams',
      duration: 273,
      rank: 835642,
      artist: { name: 'The Cranberries' },
      album: { id: 125767, title: 'Stars: The Best Of The Cranberries 1992-2002' }
    },
    {
      id: 664450,
      title: 'Dreams',
      duration: 254,
      rank: 734774,
      artist: { name: 'Fleetwood Mac' },
      album: { id: 80548, title: 'Greatest Hits' }
    },
    {
      id: 999,
      title: 'Dreams (Will Come Alive)',
      duration: 264,
      rank: 694645,
      artist: { name: '2 Brothers On the 4th Floor' },
      album: { id: 2432301, title: 'Dreams' }
    }
  ]
}
const deezerDetail = {
  id: 63480987,
  title: 'Dreams (2004 Remaster)',
  duration: 257,
  rank: 907653,
  release_date: '1977-02-04',
  track_position: 2,
  disk_number: 1,
  artist: { name: 'Fleetwood Mac' },
  album: { id: 6237061, title: 'Rumours' }
}
const sources = {
  itunes: JSON.stringify(itunesDreams),
  deezer: JSON.stringify(deezerDreams)
}
const bareDreams = {
  title: 'dreams',
  artist: 'Unknown Artist',
  album: 'Unknown Album',
  albumArtist: 'Unknown Artist',
  genre: []
}

const barePlan = discoveryPlan(bareDreams)
assert(
  barePlan.mode === 'title-only' && barePlan.query === 'dreams' && barePlan.needsLookup,
  `title-only plan: ${JSON.stringify(barePlan)}`
)

// A title-only track picks the most popular song with that name, with
// capitalized metadata and all missing fields filled. Year and track number
// come from the iTunes entry for the chosen album when available.
const popular = discoveryEvaluate(bareDreams, sources)
assert(
  popular.found &&
    popular.match.artist === 'Fleetwood Mac' &&
    popular.match.album === 'Rumours' &&
    popular.match.year === 1977 &&
    popular.match.trackNo === 2 &&
    popular.provider === 'merged' &&
    popular.detail === null,
  `most popular title-only match: ${JSON.stringify(popular)}`
)

// When only Deezer answered the search, release year and track position are
// requested from the Deezer track detail endpoint and merged on re-evaluation.
const deezerOnly = discoveryEvaluate(bareDreams, { deezer: sources.deezer })
assert(
  deezerOnly.found &&
    deezerOnly.detail &&
    deezerOnly.detail.id === '63480987' &&
    deezerOnly.match.year == null,
  `Deezer-only match requests detail: ${JSON.stringify(deezerOnly)}`
)
const enriched = discoveryEvaluate(bareDreams, {
  deezer: sources.deezer,
  deezerDetail: JSON.stringify(deezerDetail)
})
assert(
  enriched.found &&
    enriched.match.artist === 'Fleetwood Mac' &&
    enriched.match.album === 'Rumours' &&
    enriched.match.year === 1977 &&
    enriched.match.trackNo === 2 &&
    enriched.detail === null,
  `Deezer detail enrichment: ${JSON.stringify(enriched)}`
)
assert(
  popular.patch.title === 'Dreams' &&
    popular.patch.artist === 'Fleetwood Mac' &&
    popular.patch.album === 'Rumours' &&
    popular.patch.albumArtist === 'Fleetwood Mac' &&
    popular.patch.year === 1977 &&
    popular.patch.trackNo === 2 &&
    JSON.stringify(popular.patch.genre) === JSON.stringify(['Rock']),
  `title-only patch: ${JSON.stringify(popular.patch)}`
)
assert(
  JSON.stringify(popular.filled) ===
    JSON.stringify(['title', 'artist', 'album', 'albumArtist', 'year', 'trackNo', 'genre']),
  `title-only filled fields: ${JSON.stringify(popular.filled)}`
)

// Duration steers a title-only lookup to the right recording.
const cranberries = discoveryEvaluate(
  { ...bareDreams, duration: 275 },
  { ...sources, deezerDetail: JSON.stringify(deezerDetail) }
)
assert(
  cranberries.found && cranberries.match.artist === 'The Cranberries',
  `duration picks The Cranberries at 275s: ${JSON.stringify(cranberries.match)}`
)

// Duration rejects an identity match whose length is far off.
const tooShort = discoveryEvaluate(
  {
    title: 'Dreams',
    artist: 'Fleetwood Mac',
    album: 'Unknown Album',
    albumArtist: 'Fleetwood Mac',
    genre: [],
    duration: 220
  },
  { ...sources, deezerDetail: JSON.stringify(deezerDetail) }
)
assert(
  !tooShort.found && tooShort.reason === 'duration-mismatch',
  `duration mismatch rejected: ${JSON.stringify(tooShort)}`
)

// Wrong artist for the title is rejected rather than guessed.
const wrongArtist = discoveryEvaluate(
  {
    title: 'Dreams',
    artist: 'Totally Different Band',
    album: 'Unknown Album',
    albumArtist: 'Totally Different Band',
    genre: [],
    duration: 257
  },
  { ...sources, deezerDetail: JSON.stringify(deezerDetail) }
)
assert(!wrongArtist.found, `wrong artist rejected: ${JSON.stringify(wrongArtist)}`)

// A parenthetical that is part of the real title is not stripped.
const willComeAlive = discoveryEvaluate(
  { ...bareDreams, title: 'Dreams (Will Come Alive)' },
  { ...sources, deezerDetail: JSON.stringify(deezerDetail) }
)
assert(
  willComeAlive.found &&
    willComeAlive.match.title === 'Dreams (Will Come Alive)' &&
    willComeAlive.match.artist.toLowerCase() === '2 brothers on the 4th floor',
  `distinct title part kept: ${JSON.stringify(willComeAlive.match)}`
)

// Fill-only default: existing year/track number/genre stay untouched, while
// lowercase title/artist/album get their proper capitalization.
const existing = {
  title: 'dreams',
  artist: 'fleetwood mac',
  album: 'rumours',
  albumArtist: 'fleetwood mac',
  genre: ['Rock'],
  year: 1999,
  trackNo: 5,
  duration: 257
}
const fillOnly = discoveryEvaluate(existing, { ...sources, deezerDetail: JSON.stringify(deezerDetail) })
assert(
  fillOnly.found &&
    fillOnly.patch.title === 'Dreams' &&
    fillOnly.patch.artist === 'Fleetwood Mac' &&
    fillOnly.patch.album === 'Rumours' &&
    fillOnly.patch.albumArtist === 'Fleetwood Mac' &&
    fillOnly.patch.year === undefined &&
    fillOnly.patch.trackNo === undefined &&
    fillOnly.patch.genre === undefined,
  `fill-only patch keeps existing values: ${JSON.stringify(fillOnly.patch)}`
)

// Opt-in overwrite replaces existing values with the matched recording.
const overwrite = discoveryEvaluate(
  { ...existing, album: 'rumours', title: 'dreams', genre: ['Pop'] },
  { ...sources, deezerDetail: JSON.stringify(deezerDetail) },
  true
)
assert(
  overwrite.found &&
    overwrite.patch.title === 'Dreams' &&
    overwrite.patch.album === 'Rumours' &&
    overwrite.patch.year === 1977 &&
    overwrite.patch.trackNo === 2 &&
    JSON.stringify(overwrite.patch.genre) === JSON.stringify(['Rock']),
  `overwrite patch: ${JSON.stringify(overwrite.patch)}`
)

// Collaboration credits cluster across providers so missing fields (genre,
// release date) are enriched from the other database.
const collabItunes = {
  results: [
    {
      wrapperType: 'track',
      kind: 'song',
      trackId: 77,
      trackName: 'Runaway (feat. Pusha T)',
      artistName: 'Kanye West & Pusha T',
      collectionName: 'My Beautiful Dark Twisted Fantasy',
      releaseDate: '2010-11-22T08:00:00Z',
      trackTimeMillis: 547700,
      primaryGenreName: 'Hip-Hop/Rap',
      trackNumber: 9
    }
  ]
}
const collabDeezer = {
  data: [
    {
      id: 7667065,
      title: 'Runaway',
      duration: 548,
      rank: 870128,
      artist: { name: 'Kanye West' },
      album: { id: 1, title: 'My Beautiful Dark Twisted Fantasy' }
    }
  ]
}
const collabDetail = {
  id: 7667065,
  title: 'Runaway',
  duration: 548,
  rank: 870128,
  release_date: '2010-11-22',
  track_position: 9,
  artist: { name: 'Kanye West' },
  album: { id: 1, title: 'My Beautiful Dark Twisted Fantasy' }
}
const collaboration = discoveryEvaluate(
  {
    title: 'Runaway',
    artist: 'Kanye West',
    album: 'My Beautiful Dark Twisted Fantasy',
    albumArtist: 'Kanye West',
    genre: [],
    duration: 548
  },
  {
    itunes: JSON.stringify(collabItunes),
    deezer: JSON.stringify(collabDeezer),
    deezerDetail: JSON.stringify(collabDetail)
  }
)
assert(
  collaboration.found &&
    collaboration.provider === 'merged' &&
    collaboration.match.genre &&
    collaboration.match.genre[0] === 'Hip-Hop/Rap' &&
    collaboration.patch.year === 2010 &&
    collaboration.patch.trackNo === 9 &&
    JSON.stringify(collaboration.patch.genre) === JSON.stringify(['Hip-Hop/Rap']),
  `collaboration cluster fills genre/year: ${JSON.stringify(collaboration)}`
)

// A compilation with a clean-looking name ("Indie Anthems") must not beat the
// real studio album when all releases of the studio album are deluxe editions
// and the studio album group is much more popular overall.
const bhsItunes = {
  results: [
    {
      wrapperType: 'track',
      kind: 'song',
      trackId: 10,
      trackName: 'Black Hole Sun',
      artistName: 'Soundgarden',
      collectionName: 'Telephantasm',
      releaseDate: '2010-09-28T07:00:00Z',
      trackTimeMillis: 318000,
      primaryGenreName: 'Rock',
      trackNumber: 1
    },
    {
      wrapperType: 'track',
      kind: 'song',
      trackId: 11,
      trackName: 'Black Hole Sun',
      artistName: 'Soundgarden',
      collectionName: 'Superunknown (20th Anniversary)',
      releaseDate: '1994-03-08T08:00:00Z',
      trackTimeMillis: 319000,
      primaryGenreName: 'Rock',
      trackNumber: 7
    },
    {
      wrapperType: 'track',
      kind: 'song',
      trackId: 12,
      trackName: 'Black Hole Sun',
      artistName: 'Soundgarden',
      collectionName: 'Superunknown (Super Deluxe Edition)',
      releaseDate: '1994-03-08T08:00:00Z',
      trackTimeMillis: 319000,
      primaryGenreName: 'Rock',
      trackNumber: 7
    }
  ]
}
const bhsDeezer = {
  data: [
    {
      id: 78631539,
      title: 'Black Hole Sun',
      duration: 318,
      rank: 870385,
      artist: { name: 'Soundgarden' },
      album: { id: 1, title: 'Superunknown (Super Deluxe)' }
    },
    {
      id: 78631540,
      title: 'Black Hole Sun',
      duration: 318,
      rank: 462114,
      artist: { name: 'Soundgarden' },
      album: { id: 2, title: 'Indie Anthems' }
    }
  ]
}
const studioAlbum = discoveryEvaluate(
  { ...bareDreams, title: 'Black Hole Sun', duration: 319.87 },
  { itunes: JSON.stringify(bhsItunes), deezer: JSON.stringify(bhsDeezer) }
)
assert(
  studioAlbum.found &&
    studioAlbum.match.artist === 'Soundgarden' &&
    studioAlbum.match.album === 'Superunknown' &&
    studioAlbum.match.year === 1994 &&
    studioAlbum.match.trackNo === 7 &&
    studioAlbum.match.genre &&
    studioAlbum.match.genre[0] === 'Rock',
  `studio album wins over compilations and edition suffixes: ${JSON.stringify(studioAlbum)}`
)

// Music videos search by their cleaned title and tolerate channel names and
// longer video runtimes (intro/outro) while still matching the song entry.
const videoTrack = {
  title: 'PSY - GANGNAM STYLE (Official Video)',
  artist: 'officialpsy',
  album: 'Unknown Album',
  albumArtist: 'officialpsy',
  genre: [],
  duration: 252.3,
  isVideo: true
}
const videoPlan = discoveryPlan(videoTrack)
assert(
  videoPlan.mode === 'title-only' && videoPlan.query === 'PSY - GANGNAM STYLE' && videoPlan.needsLookup,
  `video plan: ${JSON.stringify(videoPlan)}`
)
const videoDeezer = {
  data: [
    {
      id: 4242,
      title: 'Gangnam Style',
      duration: 219,
      rank: 808788,
      artist: { name: 'Psy' },
      album: { id: 1, title: 'Gangnam Style' }
    }
  ]
}
const videoDetail = {
  id: 4242,
  title: 'Gangnam Style',
  duration: 219,
  rank: 808788,
  release_date: '2012-07-15',
  track_position: 1,
  artist: { name: 'Psy' },
  album: { id: 1, title: 'Gangnam Style' },
  genre: { name: 'Pop' }
}
const videoMatch = discoveryEvaluate(
  videoTrack,
  { deezer: JSON.stringify(videoDeezer), deezerDetail: JSON.stringify(videoDetail) }
)
assert(
  videoMatch.found &&
    videoMatch.match.artist === 'Psy' &&
    videoMatch.match.album === 'Gangnam Style' &&
    videoMatch.match.year === 2012 &&
    videoMatch.patch.title === 'Gangnam Style' &&
    videoMatch.patch.artist === 'Psy' &&
    videoMatch.patch.albumArtist === 'Psy' &&
    videoMatch.patch.album === 'Gangnam Style' &&
    videoMatch.patch.year === 2012 &&
    videoMatch.patch.trackNo === 1 &&
    JSON.stringify(videoMatch.patch.genre) === JSON.stringify(['Pop']),
  `video metadata match: ${JSON.stringify(videoMatch)}`
)

// Complete metadata needs no lookup; empty sources fail gracefully.
const completePlan = discoveryPlan({
  title: 'Dreams',
  artist: 'Fleetwood Mac',
  album: 'Rumours',
  albumArtist: 'Fleetwood Mac',
  genre: ['Rock'],
  year: 1977,
  trackNo: 2,
  duration: 257.8
})
assert(!completePlan.needsLookup, `complete track plan: ${JSON.stringify(completePlan)}`)
const noSource = discoveryEvaluate(bareDreams, {})
assert(
  !noSource.found && noSource.reason === 'no-source',
  `no sources handled: ${JSON.stringify(noSource)}`
)

// --- Lyrics parsing and LRCLIB matching -----------------------------------
const lrcParsed = readJson(
  '[ar:Artist]\n[00:01.50]Hello\n[00:03.00]<00:03.00>World <00:03.50>again\n',
  (p, l) => out(core.lyrics_parse_lrc(p, l))
)
assert(
  lrcParsed.synced === true &&
    lrcParsed.enhanced === true &&
    lrcParsed.lines.length === 2 &&
    lrcParsed.lines[0].time === 1500 &&
    lrcParsed.lines[0].text === 'Hello' &&
    lrcParsed.lines[1].time === 3000 &&
    lrcParsed.lines[1].text === 'World again' &&
    lrcParsed.lines[1].words.length === 2 &&
    lrcParsed.lines[1].words[1].time === 3500,
  `enhanced LRC parse: ${JSON.stringify(lrcParsed)}`
)
const lrcPlain = readJson('Line one\nLine two\n', (p, l) => out(core.lyrics_parse_lrc(p, l)))
assert(
  lrcPlain.synced === false &&
    lrcPlain.lines.length === 0 &&
    lrcPlain.plain === 'Line one\nLine two',
  `plain LRC parse: ${JSON.stringify(lrcPlain)}`
)
const lrcMixed = readJson('[00:01.00]One\nplain line\n', (p, l) => out(core.lyrics_parse_lrc(p, l)))
assert(
  lrcMixed.synced === false && lrcMixed.lines.length === 0 && lrcMixed.plain.includes('plain line'),
  `mixed LRC parse: ${JSON.stringify(lrcMixed)}`
)
const lrcMulti = readJson('[00:01.00][00:05.00]Chorus\n', (p, l) => out(core.lyrics_parse_lrc(p, l)))
assert(
  lrcMulti.synced === true &&
    lrcMulti.lines.length === 2 &&
    lrcMulti.lines[0].time === 1000 &&
    lrcMulti.lines[1].time === 5000,
  `multi-stamp LRC parse: ${JSON.stringify(lrcMulti)}`
)
const lrcEmpty = readJson('[ar:Artist]\n', (p, l) => out(core.lyrics_parse_lrc(p, l)))
assert(
  lrcEmpty.synced === false && lrcEmpty.lines.length === 0 && lrcEmpty.plain === '',
  'metadata-only LRC'
)

const embeddedParsed = readJson(
  JSON.stringify([
    {
      syncText: [
        { timestamp: 2000, text: 'Later' },
        { timestamp: 1000, text: 'Earlier' }
      ]
    }
  ]),
  (p, l) => out(core.lyrics_parse_embedded(p, l))
)
assert(
  embeddedParsed.found === true &&
    embeddedParsed.synced === true &&
    embeddedParsed.lines[0].text === 'Earlier' &&
    embeddedParsed.lines[1].text === 'Later',
  `embedded lyrics: ${JSON.stringify(embeddedParsed)}`
)
const embeddedPlain = readJson(
  JSON.stringify([{ text: '  plain embedded  ' }]),
  (p, l) => out(core.lyrics_parse_embedded(p, l))
)
assert(
  embeddedPlain.found === true && embeddedPlain.synced === false && embeddedPlain.plain === 'plain embedded',
  'embedded plain lyrics'
)
assert(
  readJson('[]', (p, l) => out(core.lyrics_parse_embedded(p, l))).found === false,
  'no embedded lyrics'
)

const exactSynced = withInput(
  JSON.stringify({ instrumental: false, syncedLyrics: ' [00:01.00]Hi ', plainLyrics: 'Hi' }),
  (p, l) => out(core.lyrics_pick_exact(p, l))
)
assert(exactSynced === '[00:01.00]Hi', `exact lyrics: ${exactSynced}`)
const exactInstrumental = withInput(
  JSON.stringify({ instrumental: true, plainLyrics: 'Hi' }),
  (p, l) => out(core.lyrics_pick_exact(p, l))
)
assert(exactInstrumental === '', 'instrumental exact lyrics ignored')
const exactPlain = withInput(
  JSON.stringify({ plainLyrics: '  only plain  ' }),
  (p, l) => out(core.lyrics_pick_exact(p, l))
)
assert(exactPlain === 'only plain', 'exact plain lyrics')

const lrclibList = [
  {
    trackName: 'Song',
    artistName: 'Artist',
    duration: 210,
    plainLyrics: 'plain words'
  },
  {
    trackName: 'Song',
    artistName: 'Artist',
    duration: 211,
    syncedLyrics: '<00:01.00>Hello <00:02.00>world'
  }
]
const lyricPick = readJson(
  JSON.stringify({ artist: 'Artist', title: 'Song', duration: 210, payload: JSON.stringify(lrclibList) }),
  (p, l) => out(core.lyrics_pick_search(p, l))
)
assert(
  lyricPick.found === true &&
    lyricPick.empty === false &&
    lyricPick.enhanced === true &&
    lyricPick.lyrics.includes('Hello'),
  `LRCLIB pick: ${JSON.stringify(lyricPick)}`
)
const lyricWrongArtist = readJson(
  JSON.stringify({ artist: 'Somebody Else', title: 'Song', duration: 210, payload: JSON.stringify(lrclibList) }),
  (p, l) => out(core.lyrics_pick_search(p, l))
)
assert(lyricWrongArtist.found === false && lyricWrongArtist.empty === false, 'LRCLIB artist gate')
const lyricEmpty = readJson(
  JSON.stringify({ artist: 'Artist', title: 'Song', payload: '[]' }),
  (p, l) => out(core.lyrics_pick_search(p, l))
)
assert(lyricEmpty.found === false && lyricEmpty.empty === true, 'LRCLIB empty list')

// --- Cover art planning and picking ----------------------------------------
const coverPlan = readJson(
  JSON.stringify({ artist: 'Unknown Artist', album: 'Unknown Album', title: 'Dreams' }),
  (p, l) => out(core.cover_plan(p, l))
)
assert(
  coverPlan.valid === true && coverPlan.term === 'Dreams' && coverPlan.entity === 'song',
  `title-only cover plan: ${JSON.stringify(coverPlan)}`
)
const albumCoverPlan = readJson(
  JSON.stringify({ artist: 'Fleetwood Mac', album: 'Rumours', title: 'Dreams' }),
  (p, l) => out(core.cover_plan(p, l))
)
assert(
  albumCoverPlan.term === 'Fleetwood Mac Rumours' && albumCoverPlan.entity === 'album',
  'album cover plan'
)
const itunesCoverPayload = {
  results: [
    {
      artistName: 'Some Other Band',
      collectionName: 'Dreams',
      artworkUrl100: 'https://img.example/100x100bb.jpg',
      collectionId: 1
    },
    {
      artistName: 'Fleetwood Mac',
      collectionName: 'Rumours',
      artworkUrl100: 'https://img.example/100x100bb.jpg',
      collectionId: 2
    }
  ]
}
const itunesPick = readJson(
  JSON.stringify({
    mode: 'cover',
    provider: 'itunes',
    query: { artist: 'Fleetwood Mac', album: 'Rumours', title: 'Dreams', name: '' },
    payload: JSON.stringify(itunesCoverPayload)
  }),
  (p, l) => out(core.cover_pick(p, l))
)
assert(
  itunesPick &&
    itunesPick.url === 'https://img.example/600x600bb.jpg' &&
    itunesPick.id === '2' &&
    itunesPick.ext === 'jpg' &&
    itunesPick.score >= 0.55,
  `iTunes cover pick: ${JSON.stringify(itunesPick)}`
)
const itunesReject = readJson(
  JSON.stringify({
    mode: 'cover',
    provider: 'itunes',
    query: { artist: 'Fleetwood Mac', album: 'Rumours', title: 'Dreams', name: '' },
    payload: JSON.stringify({
      results: [
        {
          artistName: 'Some Other Band',
          collectionName: 'Totally Different',
          artworkUrl100: 'https://img.example/100x100bb.jpg'
        }
      ]
    })
  }),
  (p, l) => out(core.cover_pick(p, l))
)
assert(itunesReject === null, 'iTunes cover confidence gate')

const deezerCoverPick = readJson(
  JSON.stringify({
    mode: 'cover',
    provider: 'deezer',
    query: { artist: 'Fleetwood Mac', album: 'Rumours', title: 'Dreams', name: '' },
    payload: JSON.stringify({
      data: [
        {
          title: 'Dreams',
          artist: { name: 'Fleetwood Mac' },
          album: {
            id: 55,
            title: 'Rumours',
            cover_xl: 'https://cdn.example/cover.webp'
          }
        }
      ]
    })
  }),
  (p, l) => out(core.cover_pick(p, l))
)
assert(
  deezerCoverPick &&
    deezerCoverPick.url === 'https://cdn.example/cover.webp' &&
    deezerCoverPick.id === '55' &&
    deezerCoverPick.ext === 'webp',
  `Deezer cover pick: ${JSON.stringify(deezerCoverPick)}`
)
const artistImagePick = readJson(
  JSON.stringify({
    mode: 'artist',
    provider: 'deezer',
    query: { name: 'Fleetwood Mac' },
    payload: JSON.stringify({
      data: [
        { name: 'Wrong Person', picture_xl: 'https://cdn.example/wrong.jpg' },
        { name: 'Fleetwood Mac', picture_big: 'https://cdn.example/mac.png' }
      ]
    })
  }),
  (p, l) => out(core.cover_pick(p, l))
)
assert(
  artistImagePick && artistImagePick.url === 'https://cdn.example/mac.png' && artistImagePick.ext === 'png',
  `artist image pick: ${JSON.stringify(artistImagePick)}`
)

// --- Metadata filename and folder-art helpers ------------------------------
const inferred = readJson('07 - Daft Punk - Around The World', (p, l) =>
  out(core.filename_infer(p, l))
)
assert(
  inferred.artist === 'Daft Punk' &&
    inferred.title === 'Around The World' &&
    inferred.trackNo === 7,
  `filename inference: ${JSON.stringify(inferred)}`
)
const inferredPlain = readJson('Just A Song', (p, l) => out(core.filename_infer(p, l)))
assert(
  inferredPlain.artist === null &&
    inferredPlain.title === 'Just A Song' &&
    inferredPlain.trackNo === null,
  `plain filename inference: ${JSON.stringify(inferredPlain)}`
)
const folderArt = readJson(
  JSON.stringify({ names: ['random.jpg', 'folder-front.png', 'cover.jpg'], preferredStem: 'Album' }),
  (p, l) => out(core.pick_folder_art(p, l))
)
assert(folderArt === 'cover.jpg', `folder art conventional name: ${folderArt}`)
const folderStem = readJson(
  JSON.stringify({ names: ['random.jpg', 'Album.png'], preferredStem: 'album' }),
  (p, l) => out(core.pick_folder_art(p, l))
)
assert(folderStem === 'Album.png', `folder art stem match: ${folderStem}`)
const folderNone = readJson(
  JSON.stringify({ names: ['readme.txt'], preferredStem: 'album' }),
  (p, l) => out(core.pick_folder_art(p, l))
)
assert(folderNone === null, 'folder art none')

// --- Catalog builder -------------------------------------------------------
const catalogLine = (locator, title, trackNo, duration) =>
  [locator, title, 'Record', 'Artist A', 'Artist A', trackNo, '', '2020', duration, '1', '/music']
    .map(encodeURIComponent)
    .join('\t')
const catalogInput = [
  catalogLine('/music/b.mp3', 'Two', '2', '220'),
  catalogLine('/music/a.mp3', 'One', '1', '180')
].join('\n')
const catalog = readJson(catalogInput, (p, l) => out(core.build_catalog(p, l)))
assert(
  catalog.albums.length === 1 &&
    catalog.albums[0].artist === 'Artist A' &&
    catalog.albums[0].album === 'Record' &&
    catalog.albums[0].year === 2020 &&
    catalog.albums[0].trackCount === 2 &&
    catalog.albums[0].duration === 400 &&
    catalog.albums[0].tracks.length === 2 &&
    catalog.albums[0].tracks[0].title === 'One' &&
    catalog.albums[0].tracks[1].title === 'Two' &&
    catalog.artists.length === 1 &&
    catalog.artists[0].name === 'Artist A' &&
    catalog.artists[0].trackCount === 2 &&
    JSON.stringify(catalog.artists[0].albums) === JSON.stringify(['Record']),
  `catalog builder: ${JSON.stringify(catalog)}`
)

// --- Queue state transitions -----------------------------------------------
const qApply = (input) => readJson(JSON.stringify(input), (p, l) => out(core.queue_apply(p, l)))

const shuffledQueue = qApply({ op: 'play_context', order: ['a', 'b', 'c', 'd'], index: 2, shuffle: true, seed: 123 })
assert(
  shuffledQueue.index === 0 &&
    shuffledQueue.order[0] === 'c' &&
    shuffledQueue.order.length === 4 &&
    JSON.stringify([...shuffledQueue.order].sort()) === JSON.stringify(['a', 'b', 'c', 'd']) &&
    JSON.stringify(shuffledQueue.original) === JSON.stringify(['a', 'b', 'c', 'd']),
  `play context shuffle: ${JSON.stringify(shuffledQueue)}`
)
const plainQueue = qApply({ op: 'play_context', order: ['a', 'b', 'c'], index: 9, shuffle: false })
assert(
  plainQueue.index === 2 && JSON.stringify(plainQueue.order) === JSON.stringify(['a', 'b', 'c']) && plainQueue.original === undefined,
  `play context clamp: ${JSON.stringify(plainQueue)}`
)
const toggledOff = qApply({ op: 'toggle_shuffle', ...shuffledQueue, nextShuffle: false })
assert(
  JSON.stringify(toggledOff.order) === JSON.stringify(['a', 'b', 'c', 'd']) &&
    toggledOff.index === 2 &&
    toggledOff.original === undefined,
  `toggle shuffle off restores original: ${JSON.stringify(toggledOff)}`
)
const playedExisting = qApply({ op: 'play_track', order: ['a', 'b'], index: 0, trackId: 'b' })
assert(playedExisting.index === 1 && playedExisting.order.length === 2, 'play existing track')
const playedNew = qApply({ op: 'play_track', order: ['a', 'b'], index: 0, trackId: 'c' })
assert(
  playedNew.index === 2 && JSON.stringify(playedNew.order) === JSON.stringify(['a', 'b', 'c']),
  'play new track appends'
)
const playedNext = qApply({ op: 'play_next', order: ['a', 'b'], index: 0, trackId: 'x' })
assert(JSON.stringify(playedNext.order) === JSON.stringify(['a', 'x', 'b']) && playedNext.index === 0, 'play next inserts')
const addedQueue = qApply({ op: 'add', order: ['a'], index: 0, trackId: 'b' })
assert(JSON.stringify(addedQueue.order) === JSON.stringify(['a', 'b']) && addedQueue.index === 0, 'add to queue')
const removedBefore = qApply({ op: 'remove', order: ['a', 'b', 'c'], index: 2, removeIndex: 0 })
assert(
  JSON.stringify(removedBefore.order) === JSON.stringify(['b', 'c']) && removedBefore.index === 1,
  'remove before current adjusts index'
)
const removedCurrent = qApply({ op: 'remove', order: ['a', 'b', 'c'], index: 2, removeIndex: 2 })
assert(
  JSON.stringify(removedCurrent.order) === JSON.stringify(['a', 'b']) && removedCurrent.index === 1,
  'remove current clamps index'
)
const movedQueue = qApply({ op: 'move', order: ['a', 'b', 'c'], index: 1, from: 1, to: 2 })
assert(
  JSON.stringify(movedQueue.order) === JSON.stringify(['a', 'c', 'b']) && movedQueue.index === 2,
  `move queue keeps current track: ${JSON.stringify(movedQueue)}`
)
const emptyRemove = qApply({ op: 'remove', order: ['a'], index: 0, removeIndex: 0 })
assert(emptyRemove.index === -1 && emptyRemove.order.length === 0, 'remove last queue entry')

// --- Vinyl album record spec (original cover3d) ----------------------------
const vinylSpec = JSON.parse(
  withInput('Artist\u0000Album', (p, l) => out(core.vinyl_spec(p, l)))
)
assert(
  vinylSpec.discBackground.includes('repeating-radial-gradient') &&
    vinylSpec.discBackground.includes('#131313 0 2px, #232323 2px 4px') &&
    vinylSpec.spinSeconds === 4 &&
    vinylSpec.perspectivePx === 1200 &&
    vinylSpec.tiltDegrees === -16 &&
    vinylSpec.labelPercent === 42 &&
    vinylSpec.coverPercent === 66.6667 &&
    vinylSpec.discLeftPercent === 33.3333,
  `vinyl spec: ${JSON.stringify(vinylSpec)}`
)

// --- Shared settings defaults (for the Tauri store) -----------------------
const settingsDefaults = withInput('', (p, l) => out(core.settings_defaults(p, l)))
const defaults = JSON.parse(settingsDefaults)
assert(
  defaults.visualizerStyle === 'mirror' &&
    defaults.progressThickness === 'normal' &&
    defaults.vinylAlbums === true &&
    defaults.keybindings?.playPause === ' ' &&
    defaults.keybindings?.fullscreen === 'f' &&
    defaults.volume === 0.8 &&
    defaults.seekStep === 5,
  `settings defaults: ${settingsDefaults.slice(0, 120)}`
)

// --- Protocol helpers (MIME + Range parsing) -------------------------------
const mimeMp3 = withInput('/music/Track.MP3', (p, l) => out(core.mime_for(p, l)))
const mimeWebp = withInput('C:\\art\\cover.webp', (p, l) => out(core.mime_for(p, l)))
const mimeUnknown = withInput('file.unknown', (p, l) => out(core.mime_for(p, l)))
assert(
  mimeMp3 === 'audio/mpeg' && mimeWebp === 'image/webp' && mimeUnknown === 'application/octet-stream',
  `mime types: ${mimeMp3}, ${mimeWebp}, ${mimeUnknown}`
)
const rangeApply = (range, size) =>
  readJson(JSON.stringify({ range, size }), (p, l) => out(core.parse_range(p, l)))
const range1019 = rangeApply('bytes=10-19', 100)
assert(
  range1019.status === 206 && range1019.start === 10 && range1019.end === 19,
  `range 10-19: ${JSON.stringify(range1019)}`
)
assert(
  rangeApply('bytes=-20', 100).start === 80 && rangeApply('bytes=-20', 100).end === 99,
  `suffix range: ${JSON.stringify(rangeApply('bytes=-20', 100))}`
)
assert(
  rangeApply('bytes=50-', 100).start === 50 && rangeApply('bytes=50-', 100).end === 99,
  'open-ended range'
)
assert(rangeApply('bytes=50-10', 100).status === 416, 'unsatisfiable range')
assert(rangeApply('bytes=90-200', 100).end === 99, 'clamped range end')

console.log(
  `[lagu] WASM smoke tests passed (${viz.length} gradient stops checked, ${albums.length} album, ${artists.artists.length} artist, ${folders.length} folder, metadata discovery ${popular.match.artist}, lyrics/cover/queue helpers, vinyl spec + protocol helpers)`
)
