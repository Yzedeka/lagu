import { protocol } from 'electron'
import { promises as fs, createReadStream } from 'node:fs'
import { Readable } from 'node:stream'
import path from 'node:path'
import { MEDIA_SCHEME } from '@shared/media'
import { mimeForCore, parseRangeCore } from './core'

/** Must run before `app.whenReady()` to make the scheme fetchable + CORS-clean. */
export function registerMediaScheme(): void {
  protocol.registerSchemesAsPrivileged([
    {
      scheme: MEDIA_SCHEME,
      privileges: {
        standard: true,
        secure: true,
        supportFetchAPI: true,
        corsEnabled: true,
        stream: true
      }
    }
  ])
}

function corsHeaders(extra: Record<string, string> = {}): Record<string, string> {
  return {
    'Access-Control-Allow-Origin': '*',
    'Access-Control-Expose-Headers': 'Content-Length, Content-Range, Accept-Ranges',
    'Accept-Ranges': 'bytes',
    'Cache-Control': 'no-cache',
    ...extra
  }
}

/**
 * Serve `lagu://local/<encoded-absolute-path>` with explicit HTTP range support.
 * Chromium needs real 206 responses to treat media as seekable - without this,
 * seeking can reset playback to the start.
 *
 * `canServe` gates every request so the scheme only exposes library media and
 * cached artwork, never arbitrary files on disk.
 */
export function handleMediaProtocol(canServe: (filePath: string) => boolean): void {
  protocol.handle(MEDIA_SCHEME, async (request) => {
    try {
      const url = new URL(request.url)
      const filePath = decodeURIComponent(url.pathname.replace(/^\//, ''))
      if (!filePath || !path.isAbsolute(filePath) || !canServe(filePath)) {
        return new Response('Not found', { status: 404, headers: corsHeaders() })
      }

      let size: number
      try {
        size = (await fs.stat(filePath)).size
      } catch {
        return new Response('Not found', { status: 404, headers: corsHeaders() })
      }

      const type = mimeForCore(filePath)
      const rangeHeader = request.headers.get('range')

      if (rangeHeader) {
        const range = parseRangeCore(rangeHeader, size)
        if (range.status === 416) {
          return new Response(null, {
            status: 416,
            headers: corsHeaders({ 'Content-Range': `bytes */${size}` })
          })
        }
        const start = range.start
        const end = range.end
        const body = Readable.toWeb(createReadStream(filePath, { start, end })) as ReadableStream
        return new Response(body, {
          status: 206,
          headers: corsHeaders({
            'Content-Type': type,
            'Content-Length': String(end - start + 1),
            'Content-Range': `bytes ${start}-${end}/${size}`
          })
        })
      }

      const body = Readable.toWeb(createReadStream(filePath)) as ReadableStream
      return new Response(body, {
        status: 200,
        headers: corsHeaders({ 'Content-Type': type, 'Content-Length': String(size) })
      })
    } catch (err) {
      console.error('[lagu] media protocol error', err)
      return new Response('Error', { status: 500, headers: corsHeaders() })
    }
  })
}
