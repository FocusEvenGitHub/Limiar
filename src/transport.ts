import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import type { Capability, Catalog, Collection, Command, Fault, MatchResult, News, Profile, Settings, Store, Tournament, View } from './types'

interface Replies {
  view: View
  catalog: Catalog
  profile: Profile
  collection: Collection
  clash: Tournament[]
  news: News[]
  store: Store
  capabilities: Capability[]
  history: MatchResult[]
  settings: Settings
}
type Call = { type: keyof Replies } | { type: 'saveSettings'; settings: Settings } | { type: 'command'; command: Command } | { type: 'simulate'; fault: Fault }

interface Transport {
  call(request: Call): Promise<unknown>
  onView(listener: (view: View) => void): Promise<unknown>
  /** Milissegundos até a primeira tela, ou `null` fora do app desktop. */
  ready(): Promise<number | null>
}

export const inTauri = '__TAURI_INTERNALS__' in globalThis

const tauri: Transport = {
  call: request => invoke('request', { request }),
  onView: listener => listen<View>('view', event => listener(event.payload)),
  ready: () => invoke('ready'),
}

/** Só em desenvolvimento: fala com `crates/client/src/bin/bridge.rs`, o mesmo núcleo do app. */
function bridge(): Transport {
  const socket = new WebSocket(import.meta.env.VITE_BRIDGE ?? 'ws://127.0.0.1:1421')
  const pending = new Map<number, PromiseWithResolvers<unknown>>()
  const listeners: ((view: View) => void)[] = []
  const open = new Promise<void>((resolve, reject) => {
    socket.onopen = () => resolve()
    socket.onerror = () => reject({ message: 'A ponte de desenvolvimento não está rodando.' })
  })
  let next = 1
  socket.onmessage = ({ data }) => {
    const message = JSON.parse(data)
    if (message.view) return listeners.forEach(listener => listener(message.view))
    const call = pending.get(message.id)
    pending.delete(message.id)
    if ('error' in message) call?.reject(message.error)
    else call?.resolve(message.ok)
  }
  return {
    async call(request) {
      await open
      const id = next++
      const call = Promise.withResolvers<unknown>()
      pending.set(id, call)
      socket.send(JSON.stringify({ id, request }))
      return call.promise
    },
    async onView(listener) { listeners.push(listener) },
    async ready() { return null },
  }
}

const offline: Transport = {
  call: () => Promise.reject({ message: 'Abra o Limiar pelo aplicativo desktop.' }),
  onView: async () => undefined,
  ready: async () => null,
}

export const transport: Transport = inTauri ? tauri : import.meta.env.DEV && import.meta.env.MODE !== 'test' ? bridge() : offline

export const get = <K extends keyof Replies>(type: K) => transport.call({ type }) as Promise<Replies[K]>
