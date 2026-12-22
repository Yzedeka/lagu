import type { QueueState, RepeatMode } from '@shared/types'
import { decodeOutput, encodeField, wasmCore, withInput } from '@renderer/wasm/laguCore'

function encodeList(items: string[]): string {
  return items.map(encodeField).join('\n')
}

export function currentId(queue: QueueState): string | null {
  const input = encodeList(queue.order)
  const id = withInput(input, (ptr, len) =>
    decodeOutput(wasmCore.queue_current_id(ptr, len, queue.index))
  )
  return id.length > 0 ? id : null
}

/** Index to play after the current one, or null to stop. */
export function nextIndex(queue: QueueState, repeat: RepeatMode): number | null {
  const index = wasmCore.queue_nav(queue.index, queue.order.length, 1, repeat === 'all' ? 1 : 0)
  return index < 0 ? null : index
}

/** Index to play before the current one, or null to stay. */
export function prevIndex(queue: QueueState, repeat: RepeatMode): number | null {
  const index = wasmCore.queue_nav(queue.index, queue.order.length, -1, repeat === 'all' ? 1 : 0)
  return index < 0 ? null : index
}

let seedCounter = 0

function nextSeed(): number {
  seedCounter = (seedCounter + 1) >>> 0
  const mixed = (Date.now() & 0xffffffff) ^ Math.floor(Math.random() * 0xffffffff)
  return ((mixed + Math.imul(seedCounter, 0x9e3779b1)) >>> 0) || 1
}

export function shuffleArray<T>(items: T[]): T[] {
  if (items.length <= 1) return [...items]
  const encoded = encodeList(items.map((item) => String(item)))
  const seed = nextSeed()
  return withInput(encoded, (ptr, len) =>
    JSON.parse(decodeOutput(wasmCore.shuffle_items(ptr, len, seed)))
  ) as T[]
}

/**
 * Puts a shuffled queue back into its pre-shuffle order. Tracks removed since
 * shuffling stay removed, and tracks added since keep their place at the end.
 */
export function unshuffleOrder(order: string[], original: string[]): string[] {
  const orderText = encodeList(order)
  const originalText = encodeList(original)
  return withInput(orderText, (orderPtr, orderLen) =>
    withInput(originalText, (origPtr, origLen) =>
      JSON.parse(
        decodeOutput(wasmCore.unshuffle_order(orderPtr, orderLen, origPtr, origLen))
      )
    )
  ) as string[]
}

export function moveItem<T>(items: T[], from: number, to: number): T[] {
  if (from === to || from < 0 || to < 0 || from >= items.length || to >= items.length) {
    return items
  }
  const encoded = encodeList(items.map((item) => String(item)))
  return withInput(encoded, (ptr, len) =>
    JSON.parse(decodeOutput(wasmCore.move_item(ptr, len, from, to)))
  ) as T[]
}

export function makeQueue(order: string[], index: number): QueueState {
  return { order: [...order], index }
}
