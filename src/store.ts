import { useEffect, useState, useSyncExternalStore } from 'react'
import { turn } from './controls'
import { get, transport } from './transport'
import type { Account, Catalog, Champion, Command, Fault, Profile, Settings, View, Wallet } from './types'

/** `account`: a conta cujos ajustes estão em `settings`. `undefined` até a primeira resposta. */
interface State { account: Account | null | undefined; view: View | null; settings: Settings; catalog: Catalog; error: string | null; startupMs: number | null; wallet: Wallet | null; profile: Profile | null }

let state: State = {
  account: undefined,
  view: null,
  settings: { motion: 'system', fullscreen: false, socialOpen: false, matchAlert: true, backdrop: '' },
  catalog: { version: '', champions: [], spells: [] },
  error: null,
  startupMs: null,
  wallet: null,
  profile: null,
}
let champions = new Map<string, Champion>()
const listeners = new Set<() => void>()

function set(patch: Partial<State>, notify = (update: () => void) => update()) {
  state = { ...state, ...patch }
  notify(() => listeners.forEach(listener => listener()))
}

const subscribe = (listener: () => void) => {
  listeners.add(listener)
  return () => { listeners.delete(listener) }
}

/** Só renderiza de novo quando o trecho selecionado muda de identidade. */
export const useStore = <T,>(select: (state: State) => T) => useSyncExternalStore(subscribe, () => select(state))

export const champion = (id: string | null) => (id ? champions.get(id) : undefined)

/** Mantém a identidade das partes iguais, para o React não redesenhar o que não mudou. */
export function share(previous: View | null, next: View): View {
  if (!previous) return next
  const result = { ...next }
  for (const key of Object.keys(next) as (keyof View)[]) {
    if (JSON.stringify(previous[key]) === JSON.stringify(next[key])) Object.assign(result, { [key]: previous[key] })
  }
  return result
}

export const messageOf = (error: unknown) =>
  typeof error === 'object' && error && 'message' in error ? String(error.message) : 'Algo deu errado. Tente de novo.'

export const fail = (error: unknown) => set({ error: messageOf(error) })
export const clearError = () => set({ error: null })
export const act = (command: Command) => transport.call({ type: 'command', command }).then(clearError, fail)
export const simulate = (fault: Fault) => transport.call({ type: 'simulate', fault }).then(clearError, fail)

/** Saldos, extrato e nível: mudam ao entrar, ao comprar e ao fim de uma partida. */
export const loadProgress = () => Promise.all([get('wallet'), get('profile')]).then(([wallet, profile]) => set({ wallet, profile }), fail)

export function saveSettings(patch: Partial<Settings>) {
  // Entre a troca de conta e a chegada dos ajustes dela, salvar gravaria os da anterior.
  if (state.account?.id !== state.view?.account?.id) return Promise.resolve()
  const previous = state.settings
  const settings = { ...previous, ...patch }
  set({ settings })
  return transport.call({ type: 'saveSettings', settings }).catch(error => {
    set({ settings: previous })
    fail(error)
  })
}

/** Troca de conta: a tela só muda depois de carregar os ajustes dela. */
async function enter(account: Account | null) {
  const settings = await get('settings')
  if (state.view?.account?.id !== account?.id) return
  set({ account, settings, wallet: null, profile: null, error: null })
  if (account) void loadProgress()
}

/** Seleção, carregamento e resultado trocam a tela inteira; o resto acontece sobre a Home. */
const stage = ({ phase: { name } }: View) => (name === 'championSelect' || name === 'loading' || name === 'postGame' ? name : 'home')

function receive(view: View) {
  const known = state.view && state.view.account?.id === view.account?.id
  const finished = known && view.phase.name === 'postGame' && state.view?.phase.name !== 'postGame'
  const cut = known && stage(state.view!) !== stage(view)
  // O estado muda já; só o aviso à tela espera a transição. Assim nenhum `View` velho passa na frente de um novo.
  set({ view: share(state.view, view) }, cut ? update => turn(update, 'phase') : undefined)
  if (!known) enter(view.account).catch(fail)
  if (finished) void loadProgress()
}

export async function start() {
  // Antes do catálogo não há nomes para mostrar. Um evento recebido durante a espera é mais novo que a resposta.
  let latest: View | undefined
  let ready = false
  await transport.onView(view => { if (ready) receive(view); else latest = view })
  const [catalog, view] = await Promise.all([get('catalog'), get('view')])
  champions = new Map(catalog.champions.map(c => [c.id, c]))
  set({ catalog })
  ready = true
  receive(latest ?? view)
}

export const reportReady = () => transport.ready().then(startupMs => set({ startupMs }), () => undefined)

export const skinName = (id: string, skin: number) => champion(id)?.skins.find(s => s.num === skin)?.name ?? champion(id)?.name ?? id

/** Carrega dados de uma tela ao abri-la e de novo quando `version` muda. */
export function useLoad<T>(load: () => Promise<T>, version?: unknown) {
  const [data, setData] = useState<T | null>(null)
  useEffect(() => {
    let alive = true
    load().then(value => { if (alive) setData(value) }, fail)
    return () => { alive = false }
  }, [version])
  return data
}
