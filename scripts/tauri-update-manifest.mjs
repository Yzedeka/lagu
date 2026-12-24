#!/usr/bin/env node
/**
 * Stage Tauri release artifacts and write the static latest.json manifest used
 * by the Tauri updater.
 *
 * Usage:
 *   node scripts/tauri-update-manifest.mjs \
 *     --version 1.0.0 \
 *     --notes "Initial Tauri release" \
 *     --windows-x86_64 "path/to/Lagu Music Player_1.0.0_x64-setup.exe"
 *
 * Each platform flag is a Tauri target key (windows-x86_64, linux-x86_64,
 * darwin-x86_64, darwin-aarch64, ...) whose value is the updater artifact path.
 * The script expects `<artifact>.sig` next to it, copies both into release/
 * and writes release/latest.json. Signed artifact filenames are preserved so
 * the signed metadata stays identical to the built bundle.
 */
import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import path from 'node:path'

const KNOWN_FLAGS = new Set(['version', 'notes', 'pub-date', 'url-base', 'release-dir', 'out'])

function usage(message) {
  if (message) console.error(`[lagu] ${message}`)
  console.error(
    'Usage: node scripts/tauri-update-manifest.mjs --version <v> [--notes <text>] [--url-base <url>] [--release-dir <dir>] [--out <file>] --<target> <artifact> ...'
  )
  process.exit(1)
}

const args = process.argv.slice(2)
const options = {}
const platforms = {}
for (let i = 0; i < args.length; i += 1) {
  const arg = args[i]
  if (!arg.startsWith('--')) usage(`unexpected argument: ${arg}`)
  const key = arg.slice(2)
  const value = args[i + 1]
  if (!value || value.startsWith('--')) usage(`missing value for --${key}`)
  i += 1
  if (KNOWN_FLAGS.has(key)) options[key] = value
  else platforms[key] = value
}

const version = options.version
if (!version) usage('--version is required')
if (Object.keys(platforms).length === 0) usage('at least one platform artifact is required')

const releaseDir = path.resolve(options['release-dir'] ?? 'release')
const outFile = path.resolve(options.out ?? path.join(releaseDir, 'latest.json'))
const urlBase = (
  options['url-base'] ?? 'https://raw.githubusercontent.com/JetArndt/lagusite/main/public/downloads'
).replace(/\/+$/, '')
const pubDate = options['pub-date'] ?? new Date().toISOString()

mkdirSync(releaseDir, { recursive: true })

const manifestPlatforms = {}
for (const [target, sourcePath] of Object.entries(platforms)) {
  const source = path.resolve(sourcePath)
  if (!existsSync(source)) usage(`artifact for ${target} not found: ${source}`)
  const sigSource = `${source}.sig`
  if (!existsSync(sigSource)) usage(`signature for ${target} not found: ${sigSource}`)
  const baseName = path.basename(source)
  const staged = path.join(releaseDir, baseName)
  copyFileSync(source, staged)
  copyFileSync(sigSource, `${staged}.sig`)
  const signature = readFileSync(sigSource, 'utf8').trim()
  manifestPlatforms[target] = {
    signature,
    url: `${urlBase}/${encodeURIComponent(baseName)}`
  }
}

const manifest = {
  version,
  notes: options.notes ?? '',
  pub_date: pubDate,
  platforms: manifestPlatforms
}
writeFileSync(outFile, `${JSON.stringify(manifest, null, 2)}\n`, 'utf8')
console.log(
  `[lagu] wrote ${path.relative(process.cwd(), outFile)} for ${Object.keys(manifestPlatforms).join(', ')}`
)
