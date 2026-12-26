import type { IconName } from './icons'
import type { Level, Mode, PlayerResult, Profile, Presence, Role } from './types'

export const clock = (seconds: number) => {
  const s = Math.max(0, Math.floor(seconds))
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`
}

/** `direct`: começa sem fila nem aceite. */
export const MODES: { mode: Mode; name: string; detail: string; direct?: boolean }[] = [
  { mode: 'draft', name: 'Escolha alternada', detail: '5×5, sem valer pontos' },
  { mode: 'rankedSolo', name: 'Ranqueada solo/duo', detail: 'Sozinho ou em dupla' },
  { mode: 'rankedFlex', name: 'Ranqueada flexível', detail: 'Grupo de até cinco' },
  { mode: 'aram', name: 'ARAM', detail: 'Uma rota, partidas curtas' },
  { mode: 'bots', name: 'Contra simulados', detail: 'Rende metade', direct: true },
  { mode: 'practice', name: 'Treino', detail: 'Todos os campeões, sem recompensa', direct: true },
  { mode: 'custom', name: 'Personalizada', detail: 'Monte os dois times', direct: true },
]

export const ROLE: Record<Role, string> = { top: 'Topo', jungle: 'Selva', mid: 'Meio', bottom: 'Atirador', support: 'Suporte', fill: 'Qualquer' }
export const LEVEL: Record<Level, string> = { easy: 'Fácil', medium: 'Médio', hard: 'Difícil' }
export const PRESENCE: Record<Presence, string> = { online: 'Online', inParty: 'Em um grupo', inGame: 'Em partida', offline: 'Offline' }

const plain = (text: string) => text.normalize('NFD').replace(/[^a-zA-Z0-9]/g, '').toLowerCase()
/** Ignora acentos, espaços e apóstrofos: "kaisa" encontra "Kai'Sa". */
export const matches = (text: string, query: string) => plain(text).includes(plain(query))

const AWARDS: [string, (p: PlayerResult) => number][] = [
  ['Mais dano', p => p.damage],
  ['Mais assistências', p => p.assists],
  ['Menos mortes', p => -p.deaths],
  ['Mais ouro', p => p.gold],
  ['Mais tropas', p => p.cs],
]

/** Um destaque verdadeiro por jogador do time, com números da própria partida. Não é nota nem estimativa de habilidade. */
export function highlight(player: PlayerResult, team: PlayerResult[]): string {
  const award = AWARDS.find(([, score]) => team.every(other => score(player) >= score(other)))
  if (award) return award[0]
  const kills = team.reduce((sum, p) => sum + p.kills, 0)
  return `Participou de ${Math.min(100, Math.round(((player.kills + player.assists) / Math.max(1, kills)) * 100))}% dos abates`
}

/** Posição em uma fila ranqueada simulada. */
export const standing = (queue?: Pick<Profile['queues'][number], 'tier' | 'points'>) =>
  queue?.tier ? `${queue.tier} · ${queue.points} ${queue.points === 1 ? 'ponto' : 'pontos'}` : 'Sem classificação'

/** Símbolo próprio de cada página de runas da simulação. */
export const RUNE: Record<string, IconName> = { Conquistador: 'conqueror', Eletrocutar: 'electrocute', 'Invocar Aery': 'aery', Guardião: 'guardian' }
export const CLASSES: [tag: string, label: string, icon: IconName][] = [
  ['Fighter', 'Lutador', 'fighter'], ['Tank', 'Tanque', 'tank'], ['Mage', 'Mago', 'mage'],
  ['Assassin', 'Assassino', 'assassin'], ['Marksman', 'Atirador', 'bottom'], ['Support', 'Suporte', 'heart'],
]
