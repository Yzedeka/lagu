import { useEffect, useRef, useState } from 'react'
import { CloseIcon, SearchIcon } from '@renderer/icons'

interface ProfileSearchProps {
  value: string
  placeholder: string
  onChange: (value: string) => void
  onClear: () => void
}

/**
 * Circular search button on detail pages that smoothly grows into a search
 * field. Escape or the clear button collapses it back into the circle.
 */
export function ProfileSearch({ value, placeholder, onChange, onClear }: ProfileSearchProps) {
  const [open, setOpen] = useState(false)
  const rootRef = useRef<HTMLDivElement | null>(null)
  const inputRef = useRef<HTMLInputElement | null>(null)

  useEffect(() => {
    if (open) inputRef.current?.focus()
  }, [open])

  useEffect(() => {
    if (!open) return
    const onPointerDown = (event: PointerEvent): void => {
      if (!rootRef.current?.contains(event.target as Node) && !value) setOpen(false)
    }
    document.addEventListener('pointerdown', onPointerDown)
    return () => document.removeEventListener('pointerdown', onPointerDown)
  }, [open, value])

  const close = (): void => {
    onClear()
    setOpen(false)
    inputRef.current?.blur()
  }

  return (
    <div ref={rootRef} className={`profile-search ${open ? 'is-open' : ''}`}>
      <button
        type="button"
        className="profile-search__btn"
        title={placeholder}
        aria-label={placeholder}
        aria-expanded={open}
        onClick={() => {
          if (!open) setOpen(true)
          else inputRef.current?.focus()
        }}
      >
        <SearchIcon size={18} />
      </button>
      <input
        ref={inputRef}
        className="profile-search__input"
        type="text"
        value={value}
        placeholder={placeholder}
        spellCheck={false}
        tabIndex={open ? 0 : -1}
        aria-hidden={!open}
        onChange={(event) => onChange(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === 'Escape') {
            event.preventDefault()
            event.stopPropagation()
            close()
          }
        }}
      />
      <button
        type="button"
        className="profile-search__clear"
        title="Clear search"
        aria-label="Clear search"
        tabIndex={open && value ? 0 : -1}
        onClick={() => {
          onClear()
          inputRef.current?.focus()
        }}
      >
        <CloseIcon size={15} />
      </button>
    </div>
  )
}
