export * from './releases'
import type { Os } from './releases'

/** Main source repository. */
export const REPO_URL = 'https://github.com/JetArndt/lagu'

/** Where Donate / Sponsor buttons point. */
export const DONATE_URL = 'https://github.com/sponsors/JetArndt'

export const OS_LABEL: Record<Os, string> = {
  windows: 'Windows',
  macos: 'macOS',
  linux: 'Linux'
}

export function detectOs(): Os {
  if (typeof navigator === 'undefined') return 'windows'
  const ua = navigator.userAgent.toLowerCase()
  if (ua.includes('win')) return 'windows'
  if (ua.includes('mac')) return 'macos'
  return 'linux'
}
