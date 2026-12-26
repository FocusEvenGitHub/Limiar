import { expect, test } from 'vitest'
import { ago, heightName, heightText, kdaText, rankHeight, rankName, ticks } from './format'

test('o ranking oficial vira altura e volta ao nome', () => {
  const rank = { queue: 'solo' as const, tier: 'GOLD', division: 'II', points: 45, wins: 0, losses: 0 }
  expect(rankName(rank)).toBe('Ouro II')
  expect(rankHeight(rank)).toBe(1445)
  expect([heightName(1445), heightText(1445)]).toEqual(['Ouro II', 'Ouro II, 45 PdL'])
  expect(rankHeight({ ...rank, tier: 'CHALLENGER', division: 'I', points: 900 })).toBe(3700)
  expect(rankHeight({ ...rank, tier: 'NOVO' })).toBeNull()
})

test('marcas do eixo são redondas e cobrem os extremos', () => {
  expect(ticks(0, 9.3)).toEqual([0, 5, 10])
  expect(ticks(0, 0)).toEqual([0, 0.5, 1])
  expect(ticks(1212, 1445, 100)).toEqual([1200, 1300, 1400, 1500])
  const wide = ticks(812, 15_300)
  expect(wide[0]).toBeLessThanOrEqual(812)
  expect(wide.at(-1)).toBeGreaterThanOrEqual(15_300)
})

test('KDA sem mortes, sem partidas e idade da consulta', () => {
  const none = { games: 0, wins: 0, remakes: 0, small: true, winRate: null, kda: null, kills: 0, deaths: 0, assists: 0, csPerMinute: null, participation: null, damagePerMinute: null, visionPerMinute: null }
  expect(kdaText(none)).toBe('—')
  expect(kdaText({ ...none, games: 1, kills: 3 })).toBe('Perfeito')
  expect(kdaText({ ...none, games: 1, kda: 3.46 })).toBe('3,5')
  expect([ago(0, 30_000), ago(0, 120_000), ago(0, 7_200_000), ago(0, 86_400_000 * 3)]).toEqual(['agora', 'há 2 min', 'há 2 h', 'há 3 dias'])
})
