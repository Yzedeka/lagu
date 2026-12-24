import { useCallback, useEffect, useRef, useState } from 'react'
import appIconUrl from '@renderer/icons/app_icon.png'
import { CheckIcon } from '@renderer/icons'
import { useUpdater } from '@renderer/state/useUpdater'
import { api } from '@renderer/lib/laguApi'

/** Seconds a downloaded update waits before installing itself. */
const AUTO_INSTALL_SECONDS = 20

/** Full-window screen shown while an update downloads and restarts the app. */
export function UpdateScreen() {
  const status = useUpdater()
  const [countdown, setCountdown] = useState<number | null>(null)
  const [installing, setInstalling] = useState(false)
  const [installError, setInstallError] = useState<string | null>(null)
  const installInFlight = useRef(false)

  const installNow = useCallback(async () => {
    if (installInFlight.current) return
    installInFlight.current = true
    setInstalling(true)
    setInstallError(null)
    try {
      await api.update.install()
    } catch (err) {
      installInFlight.current = false
      setInstalling(false)
      setInstallError(err instanceof Error ? err.message : String(err))
    }
  }, [])

  const ready = status.phase === 'ready'
  const visible =
    status.phase === 'available' || status.phase === 'downloading' || ready

  // Reset the countdown each time an update becomes ready to install.
  useEffect(() => {
    if (!ready) {
      setCountdown(null)
      setInstallError(null)
      installInFlight.current = false
      setInstalling(false)
      return
    }
    setCountdown(AUTO_INSTALL_SECONDS)
    const timer = window.setInterval(() => {
      setCountdown((value) => (value == null ? null : Math.max(0, value - 1)))
    }, 1000)
    return () => window.clearInterval(timer)
  }, [ready, status.version])

  // Everybody gets the update: once the countdown reaches zero, install and
  // restart without waiting for the user to press the button.
  useEffect(() => {
    if (!ready || countdown !== 0 || installing || installError) return
    void installNow()
  }, [countdown, installError, installNow, installing, ready])

  if (!visible) return null

  const percent = status.percent ?? 0
  let subtitle: string
  if (status.phase === 'checking') {
    subtitle = 'Checking for updates…'
  } else if (ready) {
    if (installing) subtitle = `Installing version ${status.version ?? ''} and restarting…`
    else if (countdown != null && countdown > 0) {
      subtitle = `Version ${status.version} is ready. Restarting automatically in ${countdown}s.`
    } else subtitle = `Version ${status.version} is ready to install.`
  } else if (status.version) {
    subtitle = `Downloading version ${status.version}…`
  } else {
    subtitle = 'Downloading…'
  }

  return (
    <div className="update-screen">
      <div className="update-screen__card">
        <img className="update-screen__icon" src={appIconUrl} alt="" draggable={false} />

        <div className="update-screen__title">{ready ? 'Update ready' : 'Updating Lagu'}</div>

        <div className="update-screen__sub">{subtitle}</div>

        {!ready && (
          <div
            className={`update-screen__bar ${status.phase === 'downloading' ? '' : 'is-indeterminate'}`}
          >
            <span
              style={status.phase === 'downloading' ? { width: `${percent}%` } : undefined}
            />
          </div>
        )}

        {status.phase === 'downloading' && (
          <div className="update-screen__percent">{percent}%</div>
        )}

        {ready && (
          <>
            <button
              type="button"
              className="primary-btn update-screen__action"
              onClick={() => void installNow()}
              disabled={installing}
            >
              <CheckIcon size={15} /> {installing ? 'Restarting…' : 'Restart and update'}
            </button>
            {installError && <div className="update-screen__error">{installError}</div>}
          </>
        )}
      </div>
    </div>
  )
}
