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

/** Send a state transition to the Rust queue module. */
function applyQueue(input: Record<string, unknown>): QueueState {
  return withInput(JSON.stringify(input), (ptr, len) =>
    JSON.parse(decodeOutput(wasmCore.queue_apply(ptr, len)))
  ) as QueueState
}

export function playContextQueue(order: string[], index: number, shuffle: boolean): QueueState {
  return applyQueue({
    op: 'play_context',
    order: [...order],
    index,
    shuffle,
    seed: nextSeed()
  })
}

export function playTrackQueue(queue: QueueState, trackId: string): QueueState {
  return applyQueue({ op: 'play_track', ...queue, trackId })
}

export function playNextQueue(queue: QueueState, trackId: string): QueueState {
  return applyQueue({ op: 'play_next', ...queue, trackId })
}

export function addToQueueState(queue: QueueState, trackId: string): QueueState {
  return applyQueue({ op: 'add', ...queue, trackId })
}

export function removeFromQueueState(queue: QueueState, removeIndex: number): QueueState {
  return applyQueue({ op: 'remove', ...queue, removeIndex })
}

export function moveInQueueState(queue: QueueState, from: number, to: number): QueueState {
  return applyQueue({ op: 'move', ...queue, from, to })
}

export function toggleShuffleQueue(queue: QueueState, nextShuffle: boolean): QueueState {
  return applyQueue({
    op: 'toggle_shuffle',
    ...queue,
    nextShuffle,
    seed: nextSeed()
  })
}
