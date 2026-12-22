export type BrowseSection = 'library' | 'albums' | 'artists' | 'playlists' | 'folders'

export type SidebarSelection = 'now' | BrowseSection | 'settings'

const BROWSE_SECTIONS = new Set<string>(['library', 'albums', 'artists', 'playlists', 'folders'])

export function isBrowseSection(value: SidebarSelection): value is BrowseSection {
  return BROWSE_SECTIONS.has(value)
}
