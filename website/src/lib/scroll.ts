/** Scroll to a section on the home page, navigating back home first if needed. */
export function jumpToSection(id: string): void {
  const scroll = (): void => {
    document.getElementById(id)?.scrollIntoView({ behavior: 'smooth', block: 'start' })
  }

  if (document.getElementById(id)) {
    scroll()
    return
  }

  if (location.hash !== '#/' && location.hash !== '') location.hash = '#/'
  window.setTimeout(scroll, 160)
}
