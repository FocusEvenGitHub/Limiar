import { expect, test } from 'vitest'
import { clock, highlight, matches } from './format'
import { share } from './store'
import type { PlayerResult, View } from './types'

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
