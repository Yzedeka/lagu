import { useEffect, useState } from 'react'
import simpleLaguIcon from '@/assets/simple-lagu-icon.png'
import wordmark from '@/assets/lagu-wordmark.png'
import { APP, DONATE_URL } from '@/config'
import { jumpToSection } from '@/lib/scroll'

/**
 * Sticky top bar that mirrors the app's own top bar: navigation on the left,
 * the Lagu icon + wordmark centred on the page, actions on the right.
 */
export function Nav() {
  const [scrolled, setScrolled] = useState(false)

  useEffect(() => {
    const onScroll = (): void => setScrolled(window.scrollY > 8)
    onScroll()
    window.addEventListener('scroll', onScroll, { passive: true })
    return () => window.removeEventListener('scroll', onScroll)
  }, [])

  return (
    <header className={`site-header${scrolled ? ' is-scrolled' : ''}`}>
      <div className="site-header__inner">
        <nav className="site-header__links site-header__links--left" aria-label="Page sections">
          <button type="button" className="site-header__link" onClick={() => jumpToSection('screens')}>
            Screens
          </button>
          <button type="button" className="site-header__link" onClick={() => jumpToSection('features')}>
            Features
          </button>
          <button type="button" className="site-header__link" onClick={() => jumpToSection('shortcuts')}>
            Shortcuts
          </button>
        </nav>

        <a className="site-header__brand" href="#/" aria-label={`${APP.name} home`}>
          <img className="site-header__icon" src={simpleLaguIcon} alt="" draggable={false} />
          <img className="site-header__wordmark" src={wordmark} alt={APP.name} draggable={false} />
        </a>

        <div className="site-header__links site-header__links--right">
          <a className="site-header__link" href="#/docs">
            Docs
          </a>
          <a className="site-header__link" href="#/download">
            Download
          </a>
          <a className="site-header__donate" href={DONATE_URL} target="_blank" rel="noreferrer">
            Donate
          </a>
        </div>
      </div>
    </header>
  )
}
