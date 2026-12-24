import { useEffect, useState } from 'react'
import type { UpdateStatus } from '@shared/types'
import { api } from '@renderer/lib/laguApi'

/** Live auto-update status from the Tauri backend. */
export function useUpdater(): UpdateStatus {
  const [status, setStatus] = useState<UpdateStatus>({ phase: 'idle' })

  useEffect(() => {
    let cancelled = false
    void api.update.get().then((initial) => {
      if (!cancelled) setStatus(initial)
    })
    const off = api.update.onStatus(setStatus)
    return () => {
      cancelled = true
      off()
    }
  }, [])

  return status
}
