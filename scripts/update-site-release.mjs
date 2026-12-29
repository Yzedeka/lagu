#!/usr/bin/env node
/**
 * Update the public website's release constants after staging new packages.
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
const label = version.endsWith('.0.0')
  ? `r${version.split('.').slice(0, 2).join('.')}`
  : `r${version}`
const encoded = (name) => encodeURIComponent(name.replace('{v}', version))

function patch(pattern, replacement, what) {
  if (!pattern.test(source)) throw new Error(`could not find ${what} in ${file}`)
  source = source.replace(pattern, replacement)
}

function patchUrl(name, fileName) {
  patch(
    new RegExp(`(${name}\\s*=\\s*')[^']*(')`),
    `$1/downloads/${encoded(fileName)}$2`,
    name
  )
}

patch(/(\bversion:\s*')[^']*(')/, `$1${label}$2`, 'APP.version')
patch(/(\bversionLabel:\s*')[^']*(')/, `$1${label}$2`, 'APP.versionLabel')
patchUrl('WINDOWS_DOWNLOAD_URL', 'Lagu Music Player_{v}_x64-setup.exe')
patchUrl('WINDOWS_PORTABLE_URL', 'Lagu Music Player_{v}_x64-portable.exe')
patchUrl('LINUX_DEB_URL', 'Lagu Music Player_{v}_amd64.deb')
patchUrl('LINUX_FLATPAK_URL', 'Lagu Music Player_{v}_x86_64.flatpak')

writeFileSync(file, source, 'utf8')
console.log(`[lagu] updated ${file} for ${version}`)
