#!/usr/bin/env node
/**
 * Work out which version the release workflow should publish.
 *
 * - If the source version is already ahead of the published manifest, publish it.
 * - Otherwise bump the published patch version so every app change pushed to
 *   main becomes a new update.
 * - `REQUESTED_VERSION` (manual workflow dispatch) overrides the calculation.
 *
 * Emits `version`, `bump` (true when version files need committing) and `notes`
 * for GitHub Actions via `$GITHUB_OUTPUT`, and prints a summary locally.
 */
import { execFileSync } from 'node:child_process'
import { appendFileSync, readFileSync } from 'node:fs'

const DEFAULT_MANIFEST_URL =
  'https://raw.githubusercontent.com/JetArndt/lagusite/main/public/downloads/latest.json'

function parseVersion(value) {
  const match = /^(\d+)\.(\d+)\.(\d+)$/.exec(String(value ?? '').trim())
  if (!match) return null
  return [Number(match[1]), Number(match[2]), Number(match[3])]
}

function compareVersions(a, b) {
  for (let i = 0; i < 3; i += 1) {
    if (a[i] !== b[i]) return a[i] - b[i]
  }
  return 0
}

function bumpPatch(version) {
  return `${version[0]}.${version[1]}.${version[2] + 1}`
}

function fail(message) {
  console.error(`[lagu] ${message}`)
  process.exit(1)
}

const config = JSON.parse(readFileSync('src-tauri/tauri.conf.json', 'utf8'))
const sourceText = String(config.version ?? '').trim()
const source = parseVersion(sourceText)
if (!source) fail(`invalid source version in src-tauri/tauri.conf.json: ${sourceText}`)

const manifestUrl = process.env.LAGU_PUBLISHED_MANIFEST_URL || DEFAULT_MANIFEST_URL
let publishedText = null
let published = null
try {
  const response = await fetch(`${manifestUrl}?cb=${Date.now()}`, {
    headers: { accept: 'application/json', 'cache-control': 'no-store' }
  })
  if (response.ok) {
    const manifest = await response.json()
    publishedText = String(manifest.version ?? '').trim()
    published = parseVersion(publishedText)
    if (!published) fail(`published manifest has an invalid version: ${publishedText}`)
  } else if (response.status !== 404) {
    fail(`could not read published manifest (${response.status}): ${manifestUrl}`)
  }
} catch (err) {
  if (err instanceof Error && err.message.startsWith('published manifest')) throw err
  if (err instanceof Error && err.message.startsWith('could not read')) throw err
  fail(`could not fetch published manifest: ${err instanceof Error ? err.message : String(err)}`)
}

const requestedText = String(process.env.REQUESTED_VERSION ?? '').trim()
let next
let bump
if (requestedText) {
  const requested = parseVersion(requestedText)
  if (!requested) fail(`REQUESTED_VERSION must be x.y.z, got: ${requestedText}`)
  if (published && compareVersions(requested, published) <= 0) {
    fail(`requested version ${requestedText} must be newer than published ${publishedText}`)
  }
  next = requestedText
  bump = sourceText !== requestedText
} else if (!published) {
  next = sourceText
  bump = false
} else if (compareVersions(source, published) > 0) {
  next = sourceText
  bump = false
} else {
  next = bumpPatch(published)
  bump = true
}

let headSubject = ''
try {
  headSubject = execFileSync('git', ['log', '-1', '--pretty=%s'], { encoding: 'utf8' }).trim()
} catch {
  /* git metadata is optional */
}
const notes = String(process.env.RELEASE_NOTES ?? headSubject ?? `Lagu ${next}`)
  .replace(/\s+/g, ' ')
  .trim()
  .slice(0, 300) || `Lagu ${next}`

const outputs = [`version=${next}`, `bump=${bump}`, `notes=${notes}`]
if (process.env.GITHUB_OUTPUT) {
  appendFileSync(process.env.GITHUB_OUTPUT, `${outputs.join('\n')}\n`)
}
console.log(
  `[lagu] published=${publishedText ?? 'none'} source=${sourceText} next=${next} bump=${bump}`
)
