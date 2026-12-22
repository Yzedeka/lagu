#!/usr/bin/env node
import { execFileSync } from 'node:child_process'
import { copyFileSync, existsSync, mkdirSync, statSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const manifest = path.join(root, 'rust', 'lagu-core', 'Cargo.toml')
const targetDir = process.env.CARGO_TARGET_DIR || path.join(root, 'rust', 'target')
const env = { ...process.env, CARGO_TARGET_DIR: targetDir }

execFileSync(
  'cargo',
  ['build', '--release', '--target', 'wasm32-unknown-unknown', '--manifest-path', manifest],
  { stdio: 'inherit', env }
)

const built = path.join(targetDir, 'wasm32-unknown-unknown', 'release', 'lagu_core.wasm')
if (!existsSync(built)) {
  console.error(`[lagu] WASM build output missing: ${built}`)
  process.exit(1)
}
const destDir = path.join(root, 'src', 'renderer', 'src', 'wasm')
mkdirSync(destDir, { recursive: true })
const dest = path.join(destDir, 'lagu_core.wasm')
copyFileSync(built, dest)
console.log(`[lagu] copied ${path.relative(root, dest)} (${statSync(dest).size} bytes)`)
