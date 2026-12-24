#!/usr/bin/env node
/**
 * Set the app version across every manifest that carries it.
 *
 * Usage: node scripts/set-version.mjs 1.0.1
 */
import { readFileSync, writeFileSync } from 'node:fs'

const version = String(process.argv[2] ?? '').trim()
if (!/^\d+\.\d+\.\d+$/.test(version)) {
  console.error('Usage: node scripts/set-version.mjs <major.minor.patch>')
  process.exit(1)
}

function writeJson(file, update) {
  const data = JSON.parse(readFileSync(file, 'utf8'))
  update(data)
  writeFileSync(file, `${JSON.stringify(data, null, 2)}\n`, 'utf8')
  console.log(`[lagu] updated ${file} -> ${version}`)
}

function patchText(file, pattern, replacement) {
  const source = readFileSync(file, 'utf8')
  if (!pattern.test(source)) throw new Error(`version field not found in ${file}`)
  writeFileSync(file, source.replace(pattern, replacement), 'utf8')
  console.log(`[lagu] updated ${file} -> ${version}`)
}

writeJson('package.json', (data) => {
  data.version = version
})

writeJson('package-lock.json', (data) => {
  data.version = version
  if (data.packages?.['']) data.packages[''].version = version
})

writeJson('src-tauri/tauri.conf.json', (data) => {
  data.version = version
})

patchText(
  'src-tauri/Cargo.toml',
  /(\[package\][\s\S]*?\nversion\s*=\s*")[^"]+(")/,
  `$1${version}$2`
)

patchText(
  'src-tauri/Cargo.lock',
  /(\[\[package\]\]\r?\nname\s*=\s*"lagu"\r?\nversion\s*=\s*")[^"]+(")/,
  `$1${version}$2`
)
