import { useEffect, useState } from 'react'
import { api } from '@renderer/lib/laguApi'

const cache = new Map<string, Promise<string | null>>()

function artistImageFor(name: string): Promise<string | null> {
  const key = name.toLowerCase()
  let entry = cache.get(key)
  if (!entry) {
    entry = api.artwork.artistImage(name).catch(() => null)
    cache.set(key, entry)
  }
  return entry
}

export function useArtistImage(name: string | null | undefined): string | null {
  const [url, setUrl] = useState<string | null>(null)

  useEffect(() => {
    let cancelled = false
    if (!name) {
      setUrl(null)
      return
    }
    void artistImageFor(name).then((result) => {
      if (!cancelled) setUrl(result)
    })
    return () => {
      cancelled = true
    }
  }, [name])

  return url
}
