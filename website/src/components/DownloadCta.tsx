import { APP, REPO_URL } from '@/config'
import { DownloadIcon } from '@/icons'

/** Closing call-to-action on the home page. Installers are placeholders for now. */
export function DownloadCta() {
  return (
    <section className="cta-band" aria-labelledby="cta-title">
      <div className="cta-panel">
        <h2 className="cta-panel__title" id="cta-title">
          Lagu {APP.versionLabel} is on the way.
        </h2>
        <p className="cta-panel__text">
          Installers for Windows, macOS and Linux are not available just yet. The download
          buttons are placeholders for now. Follow the repository to hear when builds land.
        </p>
        <div className="cta-panel__actions">
          <a className="btn btn--primary btn--lg" href="#/download">
            <DownloadIcon size={19} />
            <span className="btn__stack">
              <span>Download {APP.name}</span>
              <small>Coming soon</small>
            </span>
          </a>
          <a className="btn btn--ghost btn--lg" href={REPO_URL} target="_blank" rel="noreferrer">
            Follow on GitHub
          </a>
        </div>
      </div>
    </section>
  )
}
