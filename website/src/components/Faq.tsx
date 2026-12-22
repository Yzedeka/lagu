const FAQ: { q: string; a: string }[] = [
  {
    q: 'Is Lagu free?',
    a: 'Yes. Lagu is free to use and the source is available on GitHub. Sponsorships are completely optional and help keep development going.'
  },
  {
    q: 'Do I need an account?',
    a: 'No. There is no sign-in and no cloud. Your library, playlists and settings stay on your own machine.'
  },
  {
    q: 'Can I download music with it?',
    a: 'No. Lagu is a local music player: add folders from your disk and play them. Downloads, YouTube/yt-dlp and remote streams are intentionally not part of it.'
  },
  {
    q: 'What audio formats work?',
    a: 'MP3, M4A/AAC, FLAC, OGG/Vorbis, Opus, WAV and more. Files in formats Chromium cannot decode are listed as unsupported instead of being silently skipped.'
  },
  {
    q: 'Will it change my music files?',
    a: 'Never. Lagu reads files where they live. Metadata edits, covers, playlists and lyrics are stored separately in your Lagu data folder.'
  },
  {
    q: 'Does it need the internet?',
    a: 'No. The player works fully offline. Optional lookups for missing cover art and synced lyrics can be turned off in Settings.'
  },
  {
    q: 'Is r1.0 available to download?',
    a: 'Not yet. Lagu r1.0 is in development and installers are coming soon. Keep an eye on the GitHub repository for updates.'
  },
  {
    q: 'Can I set it as my default music player?',
    a: 'Yes. Packaged builds register common audio types so opening a file with Lagu adds it to your library and starts playing it.'
  }
]

export function Faq() {
  return (
    <section className="section" id="faq">
      <div className="faq-layout">
        <div className="faq-intro">
          <h2 className="section-title">FAQ</h2>
          <p className="section-lead">
            Everything you might want to know before adding your first folder. More detail lives
            in the <a className="text-link" href="#/docs">documentation</a>.
          </p>
        </div>

        <div className="faq-list">
          {FAQ.map((item) => (
            <details className="faq__item" key={item.q}>
              <summary className="faq__q">{item.q}</summary>
              <p className="faq__a">{item.a}</p>
            </details>
          ))}
        </div>
      </div>
    </section>
  )
}
