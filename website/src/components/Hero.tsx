import { useMemo } from 'react'
import { OS_LABEL, detectOs } from '@/config'
import { AppleIcon, DownloadIcon, LinuxIcon, WindowsIcon } from '@/icons'
import meshGradient from '@/assets/mesh-gradient.webp'

export function Hero() {
  const os = useMemo(detectOs, [])
  const osLabel = OS_LABEL[os]

  return (
    <header className="hero">
      <div
        className="hero__mesh"
        style={{ backgroundImage: `url(${meshGradient})` }}
        aria-hidden
      />
      <div className="hero__copy">
        <h1 className="hero__title">Lagu Music Player</h1>

        <p className="hero__lead">
          Lagu is a local-first desktop player for the music you already own. A real queue keeps
          you in control, and everything stays on your machine.
        </p>

        <div className="hero__actions">
          <a className="btn btn--primary btn--lg" href="#/download">
            <DownloadIcon size={19} />
            <span className="btn__stack">
              <span>Download for {osLabel}</span>
              <small>Coming soon</small>
            </span>
          </a>
        </div>

        <div className="hero__platforms">
          <a className="platform-pill" href="#/download">
            <WindowsIcon size={16} /> Windows
          </a>
          <a className="platform-pill" href="#/download">
            <AppleIcon size={16} /> macOS
          </a>
          <a className="platform-pill" href="#/download">
            <LinuxIcon size={16} /> Linux
          </a>
        </div>
      </div>
    </header>
  )
}
