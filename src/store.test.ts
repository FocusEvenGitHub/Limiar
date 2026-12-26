import { expect, test } from 'vitest'
import { clock, highlights, matches } from './format'
import { share } from './store'
import type { PlayerResult, View } from './types'

const view = (): View => ({
  connection: 'connected',
  phase: { name: 'home' },
  friends: [{ id: 'f1', name: 'Marola', presence: 'online' }],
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
  const next: View = { ...view(), phase: { name: 'matchmaking', modeLabel: 'x', startedAt: 1, estimateSecs: 2 } }
  expect(share(view(), next).phase).toBe(next.phase)
})

test('clock nunca mostra tempo negativo', () => {
  expect([clock(-3), clock(9), clock(75)]).toEqual(['0:00', '0:09', '1:15'])
})

test('busca ignora acentos e apóstrofos', () => {
  expect(matches("Kai'Sa", 'kaisa') && matches('Séraphine', 'sera') && matches('Ahri', '')).toBe(true)
  expect(matches('Ahri', 'zed')).toBe(false)
})

test('destaques acumulam no mesmo jogador', () => {
  const player = (name: string, damage: number, assists: number, deaths: number) => ({ name, damage, assists, deaths }) as PlayerResult
  const [a, b] = [player('a', 10, 9, 5), player('b', 5, 1, 0)]
  const result = highlights([a, b])
  expect(result.get(a)).toBe('Mais dano · Mais assistências')
  expect(result.get(b)).toBe('Menos mortes')
})
