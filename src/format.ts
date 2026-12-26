import type { Mode, PlayerResult, Presence, Role } from './types'

export const clock = (seconds: number) => {
  const s = Math.max(0, Math.floor(seconds))
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`
}

export const MODES: { mode: Mode; name: string; detail: string }[] = [
  { mode: 'draft', name: 'Escolha alternada', detail: '5×5, sem valer pontos' },
  { mode: 'rankedSolo', name: 'Ranqueada solo/duo', detail: 'Sozinho ou em dupla' },
  { mode: 'rankedFlex', name: 'Ranqueada flexível', detail: 'Grupo de até cinco' },
  { mode: 'aram', name: 'ARAM', detail: 'Uma rota, partidas curtas' },
]

export const ROLE: Record<Role, string> = { top: 'Topo', jungle: 'Selva', mid: 'Meio', bottom: 'Atirador', support: 'Suporte', fill: 'Qualquer' }
export const PRESENCE: Record<Presence, string> = { online: 'Online', away: 'Ausente', inGame: 'Em partida', offline: 'Offline' }

const plain = (text: string) => text.normalize('NFD').replace(/[^a-zA-Z0-9]/g, '').toLowerCase()
/** Ignora acentos, espaços e apóstrofos: "kaisa" encontra "Kai'Sa". */
export const matches = (text: string, query: string) => plain(text).includes(plain(query))

/** Destaques com números da própria partida. Não é nota nem estimativa de habilidade. */
export function highlights(players: PlayerResult[]): Map<PlayerResult, string> {
  const result = new Map<PlayerResult, string>()
  const award = (label: string, score: (p: PlayerResult) => number) => {
    const [best] = players.toSorted((a, b) => score(b) - score(a))
    if (best) result.set(best, [result.get(best), label].filter(Boolean).join(' · '))
  }
  award('Mais dano', p => p.damage)
  award('Mais assistências', p => p.assists)
  award('Menos mortes', p => -p.deaths)
  return result
}
