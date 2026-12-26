import { invoke } from '@tauri-apps/api/core'
import { inTauri } from '../transport'

// Espelha à mão as respostas de `crates/analytics`. Nada aqui se mistura com `src/types.ts`, da simulação.
export interface Named { id: number; name: string; key?: string }
export interface Status { source: 'demo' | 'riot'; servers: { id: string; name: string }[]; examples: string[] }
interface Part<T> { fetchedAt: number; stale: boolean; value: T }
export interface Rank { queue: 'solo' | 'flex'; tier: string; division: string; points: number; wins: number; losses: number }
export interface Profile {
  source: Status['source']; name: string; tag: string; server: string
  summoner: Part<{ level: number }>
  ranks: Part<Rank[]> | null
  mastery: Part<{ champion: Named; level: number; points: number }[]> | null
  rankHistory: { day: number; ranks: Rank[] }[]
}
export type Queue = 'solo' | 'flex' | 'normal' | 'aram'
export interface Game {
  id: string; queue: Queue; playedAt: number; seconds: number; win: boolean; remake: boolean
  champion: Named; role: string; kills: number; deaths: number; assists: number; teamKills: number
  cs: number; gold: number; damage: number; vision: number
  items: Named[]; runes: Named[]; secondary: Named | null
  others: { champion: Named; ally: boolean; kills: number; deaths: number; assists: number }[]
}
export interface Usage extends Named { games: number; wins: number; kda: number | null }
interface Measure { value: number; average: number }
export interface Point { id: string; playedAt: number; champion: string; win: boolean; kda: Measure; cs: Measure | null; damage: Measure }
export interface Report {
  summary: {
    games: number; wins: number; remakes: number; small: boolean; winRate: number | null; kda: number | null
    kills: number; deaths: number; assists: number; csPerMinute: number | null; participation: number | null
    damagePerMinute: number | null; visionPerMinute: number | null
  }
  evolution: Point[]; champions: Usage[]; items: Usage[]; runes: Usage[]
}
export interface Matches { total: number; checked: number; fault: Fault | null; fetchedAt: number; stale: boolean; report: Report; games: Game[] }
export interface Timeline { minutes: { minute: number; gold: number; cs: number }[]; purchases: { minute: number; items: Named[] }[] }
export interface Fault { code: string; message: string; retryAfter?: number | null }
export interface Who { riotId: string; server: string }

const OFF: Fault = { code: 'off', message: 'O serviço da Análise não está rodando neste computador.' }

async function ask<T>(path: string, params: Record<string, string> = {}, forget = false): Promise<T> {
  if (inTauri) return invoke<T>('analytics', { path, params, forget })
  // Em desenvolvimento, o Vite repassa ao `gateway`.
  const response = await fetch(`/analytics/${path}?${new URLSearchParams(params)}`, { method: forget ? 'DELETE' : 'GET', headers: { 'x-limiar': '1' } }).catch(() => null)
  const body = await response?.json().catch(() => null)
  if (!response?.ok) throw body ?? OFF
  return body
}

export const faultOf = (error: unknown): Fault =>
  typeof error === 'object' && error && 'code' in error && 'message' in error ? (error as Fault) : { code: 'internal', message: 'Algo deu errado. Tente de novo.' }

export const status = () => ask<Status>('status')
export const profile = (who: Who) => ask<Profile>('profile', { ...who })
export const matches = (who: Who, queue: Queue | '', count: number) => ask<Matches>('matches', { ...who, queue, count: String(count) })
export const timeline = (who: Who, id: string) => ask<Timeline>('match', { ...who, id })
export const forget = (who: Who) => ask<{ forgotten: boolean }>('profile', { ...who }, true)
