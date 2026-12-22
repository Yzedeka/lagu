import { AppleIcon, DownloadIcon, LinuxIcon, MusicIcon, WindowsIcon } from '@/icons'
import { APP, REPO_URL, type Os } from '@/config'

const PLATFORMS: {
  os: Os
  name: string
  detail: string
  icon: typeof WindowsIcon
}[] = [
  { os: 'windows', name: 'Windows', detail: 'Installer (x64)', icon: WindowsIcon },
  { os: 'macos', name: 'macOS', detail: 'Apple Silicon & Intel', icon: AppleIcon },
  { os: 'linux', name: 'Linux', detail: 'AppImage, deb, rpm, Flatpak', icon: LinuxIcon }
]

export function DownloadsPage() {
  return (
    <section className="downloads-page">
      <a className="back-link" href="#/">
        <span aria-hidden>←</span> Back to home
      </a>

      <div className="page-head">
        <span className="badge">{APP.versionLabel}</span>
        <h1 className="page-title">Download {APP.name}</h1>
        <p className="page-lead">
          {APP.name} {APP.versionLabel} is almost ready. Installers for every platform are
          coming soon. The buttons are here so you know where to find them.
        </p>
      </div>

      <div className="platform-grid">
        {PLATFORMS.map((platform) => {
          const Icon = platform.icon
          return (
            <article className="platform-card" key={platform.os}>
              <div className="platform-card__icon">
                <Icon size={22} />
              </div>
              <h2 className="platform-card__name">{platform.name}</h2>
              <p className="platform-card__detail">{platform.detail}</p>
              <button type="button" className="btn btn--ghost btn--full" disabled>
                <DownloadIcon size={17} />
                Coming soon
              </button>
            </article>
          )
        })}
      </div>

      <div className="downloads-note">
        <span className="downloads-note__icon">
          <MusicIcon size={19} />
        </span>
        <div>
          <strong>No downloads are available yet.</strong>
          <p>
            In the meantime you can follow the project on{' '}
            <a href={REPO_URL} target="_blank" rel="noreferrer">
              GitHub
            </a>
            . {APP.name} is a local-first music player for music you already own, with no
            streaming, no accounts and no lock-in.
          </p>
        </div>
      </div>
    </section>
  )
}
