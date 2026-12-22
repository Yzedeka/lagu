import simpleLaguIcon from '@/assets/simple-lagu-icon.png'
import wordmark from '@/assets/lagu-wordmark.png'
import { APP, DONATE_URL, REPO_URL } from '@/config'
import { jumpToSection } from '@/lib/scroll'

export function Footer() {
  return (
    <footer className="footer">
      <div className="footer__inner">
        <a className="footer__brand" href="#/" aria-label={`${APP.name} home`}>
          <img className="footer__icon" src={simpleLaguIcon} alt="" draggable={false} />
          <img className="footer__wordmark" src={wordmark} alt={APP.name} draggable={false} />
        </a>

        <p className="footer__tagline">
          A lightweight desktop player for your local music library. Your files, your machine,
          nothing in the way.
        </p>

        <nav className="footer__links" aria-label="Footer">
          <button type="button" onClick={() => jumpToSection('screens')}>
            Screens
          </button>
          <button type="button" onClick={() => jumpToSection('features')}>
            Features
          </button>
          <button type="button" onClick={() => jumpToSection('shortcuts')}>
            Shortcuts
          </button>
          <button type="button" onClick={() => jumpToSection('faq')}>
            FAQ
          </button>
          <a href="#/docs">Docs</a>
          <a href="#/download">Download</a>
          <a href={REPO_URL} target="_blank" rel="noreferrer">
            GitHub
          </a>
          <a href={DONATE_URL} target="_blank" rel="noreferrer">
            Donate
          </a>
        </nav>

        <div className="footer__base">
          <span>
            {APP.name} {APP.versionLabel}
          </span>
          <span>Local-first · Built with Electron, React and Rust</span>
        </div>
      </div>
    </footer>
  )
}
