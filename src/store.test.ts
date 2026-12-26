import { readFileSync } from 'node:fs'
import { expect, test } from 'vitest'
import { emoteOf } from './emote'
import { clock, highlight, matches, standout, summary } from './format'
import { LANES, plays } from './roles'
import { share } from './store'
import type { MatchResult, PlayerResult, View } from './types'

const view = (): View => ({
  account: { id: 1, name: 'Ana' },
  unsaved: false,
  connection: 'connected',
  phase: { name: 'home' },
  friends: [{ id: 'f1', name: 'Marola', relation: 'friend', presence: 'online', unread: 0 }],
  invites: [],
  chat: null,
  messages: [],
  diagnostics: { applied: 0, stale: 0, unknown: 0, resyncs: 0 },
})

test('share mantém a identidade do que não mudou', () => {
  const before = view()
  const after = share(before, { ...view(), diagnostics: { applied: 1, stale: 0, unknown: 0, resyncs: 0 } })
  expect(after.friends).toBe(before.friends)
  expect(after.phase).toBe(before.phase)
  expect(after.diagnostics.applied).toBe(1)
})

test('share troca o estado quando a fase muda', () => {
  const next: View = { ...view(), phase: { name: 'matchmaking', modeLabel: 'x', startedAt: 1, estimateSecs: 2, members: [], limit: 5, notice: null } }
  expect(share(view(), next).phase).toBe(next.phase)
})

test('clock nunca mostra tempo negativo', () => {
  expect([clock(-3), clock(9), clock(75)]).toEqual(['0:00', '0:09', '1:15'])
})

test('busca ignora acentos e apóstrofos', () => {
  expect(matches("Kai'Sa", 'kaisa') && matches('Séraphine', 'sera') && matches('Ahri', '')).toBe(true)
  expect(matches('Ahri', 'zed')).toBe(false)
})

test('todo aliado recebe um destaque verdadeiro', () => {
  const player = (damage: number, assists: number, deaths: number, kills = 1) => ({ damage, assists, deaths, kills, gold: 0, cs: 0 }) as PlayerResult
  const [a, b, c] = [{ ...player(10, 9, 5), gold: 5, cs: 5 }, player(5, 1, 0), player(4, 1, 3)]
  const team = [a, b, c]
  expect(team.map(p => highlight(p, team))).toEqual(['Mais dano', 'Menos mortes', 'Participou de 67% dos abates'])
})

const player = (patch: Partial<PlayerResult>): PlayerResult => ({ name: 'x', champion: 'Ahri', skin: 0, ally: true, me: false, spells: [], runePage: '', kills: 0, deaths: 0, assists: 0, damage: 0, gold: 0, cs: 0, ...patch }) as PlayerResult

test('destaque: quem mais pesou no time, e ninguém quando joga sozinho', () => {
  const quiet = player({ kills: 2, deaths: 6, damage: 5000, gold: 5000 })
  const star = player({ kills: 8, assists: 2, deaths: 1, damage: 20000, gold: 12000 })
  const foe = player({ ally: false, kills: 20 })
  expect(standout([quiet, star, foe], true)).toBe(star)
  expect(standout([quiet, star, foe], false)).toBeUndefined()
})

test('resumo soma as partidas da conta, sem dividir por zero', () => {
  const match = (win: boolean, me: Partial<PlayerResult>) => ({ win, durationSecs: 1200, players: [player({ me: true, ...me }), player({ kills: 99 })] }) as MatchResult
  const s = summary([match(true, { kills: 4, assists: 6, cs: 100 }), match(false, { kills: 2, deaths: 4, cs: 60 }), match(true, { champion: 'Jinx' })])
  expect(s).toMatchObject({ games: 3, wins: 2, kda: 3 })
  expect(s.cs).toBeCloseTo(160 / 60)
  expect(s.champions.map(c => [c.id, c.games, c.wins])).toEqual([['Ahri', 2, 1], ['Jinx', 1, 1]])
  expect(summary([])).toMatchObject({ games: 0, kda: 0, champions: [] })
})

test('todo campeão do catálogo tem uma ou mais funções', () => {
  const { champions } = JSON.parse(readFileSync('crates/client/src/catalog.json', 'utf8')) as { champions: { id: string }[] }
  expect(champions.filter(c => !LANES.some(role => plays(c.id, role))).map(c => c.id)).toEqual([])
})

test('só um atalho conhecido e sozinho vira emote', () => {
  expect([':festa:', 'oi :festa:', ':nada:', 'festa', ':constructor:'].map(emoteOf)).toEqual(['festa', undefined, undefined, undefined, undefined])
})
