/**
 * Release metadata shown across the site.
 * r1.0 installers are not available yet, so there are no download files.
 */
export const APP = {
  name: 'Lagu',
  version: 'r1.0',
  versionLabel: 'r1.0',
  tagline: 'A lightweight, local-first desktop music player for your own library.'
} as const

export type Os = 'windows' | 'macos' | 'linux'
