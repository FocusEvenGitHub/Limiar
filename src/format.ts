import type { IconName } from './icons'
import type { HonorKind, Level, MatchResult, Mode, PlayerResult, Profile, Presence, Role } from './types'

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

/** Opções dos seletores visuais. Função, nível e modo têm ícone com o próprio nome. */
export const LEVELS = (Object.keys(LEVEL) as Level[]).map(value => ({ value, label: LEVEL[value], icon: value }))
export const ROLES = (Object.keys(ROLE) as Role[]).map(value => ({ value, label: ROLE[value], icon: value }))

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
  return `Participou de ${participation(player, team)}% dos abates`
}

const share = (player: PlayerResult, team: PlayerResult[], of: (p: PlayerResult) => number) =>
  of(player) / Math.max(1, team.reduce((sum, p) => sum + of(p), 0))

/** Parte dos abates do time em que o jogador esteve, em porcentagem. */
export const participation = (player: PlayerResult, team: PlayerResult[]) =>
  Math.min(100, Math.round(((player.kills + player.assists) / Math.max(1, team.reduce((sum, p) => sum + p.kills, 0))) * 100))

/** Quem mais pesou no time: participação, dano e ouro, menos mortes. Sozinho não há com quem comparar. */
export function standout(players: PlayerResult[], ally: boolean): PlayerResult | undefined {
  const team = players.filter(p => p.ally === ally)
  const weight = (p: PlayerResult) => participation(p, team) / 100 + share(p, team, x => x.damage) + share(p, team, x => x.gold) - share(p, team, x => x.deaths)
  return team.length > 1 ? team.reduce((best, p) => (weight(p) > weight(best) ? p : best)) : undefined
}

export const STATS: [label: string, of: (p: PlayerResult, team: PlayerResult[]) => number, unit?: string][] = [
  ['Dano', p => p.damage],
  ['Ouro', p => p.gold],
  ['Tropas', p => p.cs],
  ['Participação', participation, '%'],
]

/** Resumo de uma conta nas partidas dadas. */
export function summary(history: MatchResult[]) {
  const games = history.flatMap(m => {
    const me = m.players.find(p => p.me)
    return me ? [{ ...me, win: m.win, minutes: m.durationSecs / 60 }] : []
  })
  const of = (list: typeof games) => {
    const sum = (value: (g: (typeof games)[number]) => number) => list.reduce((total, g) => total + value(g), 0)
    const minutes = Math.max(1, sum(g => g.minutes))
    return {
      games: list.length,
      wins: sum(g => Number(g.win)),
      kda: (sum(g => g.kills) + sum(g => g.assists)) / Math.max(1, sum(g => g.deaths)),
      damage: sum(g => g.damage) / minutes,
      cs: sum(g => g.cs) / minutes,
    }
  }
  const champions = [...new Set(games.map(g => g.champion))].map(id => ({ id, ...of(games.filter(g => g.champion === id)) }))
  return { ...of(games), champions: champions.sort((a, b) => b.games - a.games || b.wins - a.wins).slice(0, 5) }
}

export const HONOR: Record<HonorKind, { label: string; icon: IconName }> = {
  calm: { label: 'Calma', icon: 'calm' },
  teamwork: { label: 'Parceria', icon: 'teamwork' },
  leadership: { label: 'Liderança', icon: 'leadership' },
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
