#!/usr/bin/env node
/**
 * Update the public website's release constants after staging a new installer.
 *
 * Usage: node scripts/update-site-release.mjs <lagusite-checkout> <version>
 */
import { readFileSync, writeFileSync } from 'node:fs'
import path from 'node:path'

const siteDir = process.argv[2]
const version = String(process.argv[3] ?? '').trim()
if (!siteDir || !/^\d+\.\d+\.\d+$/.test(version)) {
  console.error('Usage: node scripts/update-site-release.mjs <lagusite-dir> <version>')
  process.exit(1)
}

const file = path.join(siteDir, 'src', 'releases.ts')
let source = readFileSync(file, 'utf8')
const label = `r${version}`
const encodedInstaller = encodeURIComponent(`Lagu Music Player_${version}_x64-setup.exe`)

function patch(pattern, replacement, what) {
  if (!pattern.test(source)) throw new Error(`could not find ${what} in ${file}`)
  source = source.replace(pattern, replacement)
}

patch(/(\bversion:\s*')[^']*(')/, `$1${label}$2`, 'APP.version')
patch(/(\bversionLabel:\s*')[^']*(')/, `$1${label}$2`, 'APP.versionLabel')
patch(
  /(WINDOWS_DOWNLOAD_URL\s*=\s*')[^']*(')/,
  `$1/downloads/${encodedInstaller}$2`,
  'WINDOWS_DOWNLOAD_URL'
)

writeFileSync(file, source, 'utf8')
console.log(`[lagu] updated ${file} for ${version}`)
