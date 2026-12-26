import type { Queue, Rank, Report } from './api'

export const QUEUE: Record<Queue, string> = { solo: 'Solo/duo', flex: 'Flex', normal: 'Normal', aram: 'ARAM' }
const TIERS = ['IRON', 'BRONZE', 'SILVER', 'GOLD', 'PLATINUM', 'EMERALD', 'DIAMOND', 'MASTER', 'GRANDMASTER', 'CHALLENGER']
const TIER = ['Ferro', 'Bronze', 'Prata', 'Ouro', 'Platina', 'Esmeralda', 'Diamante', 'Mestre', 'Grão-mestre', 'Desafiante']
const DIVISIONS = ['IV', 'III', 'II', 'I']
const APEX = 7

const decimal = new Intl.NumberFormat('pt-BR', { maximumFractionDigits: 1 })
const integer = new Intl.NumberFormat('pt-BR', { maximumFractionDigits: 0 })
export const one = (n: number) => decimal.format(n)
export const whole = (n: number) => integer.format(n)
export const percent = (n: number | null) => (n === null ? '—' : `${integer.format(n)}%`)
export const or = (n: number | null, format = one) => (n === null ? '—' : format(n))

export function rankName({ tier, division }: Pick<Rank, 'tier' | 'division'>) {
  const index = TIERS.indexOf(tier)
  return index < 0 ? tier : index >= APEX ? TIER[index]! : `${TIER[index]} ${division}`
}

/** Altura do ranking oficial no gráfico: cada divisão vale 100 pontos. É só a posição na escala da Riot, não uma nota. */
export function rankHeight({ tier, division, points }: Rank) {
  const index = TIERS.indexOf(tier)
  if (index < 0) return null
  return index >= APEX ? APEX * 400 + points : index * 400 + Math.max(0, DIVISIONS.indexOf(division)) * 100 + points
}
export function heightName(height: number) {
  const index = Math.floor(height / 400)
  return index >= APEX ? `Mestre+ ${whole(height - APEX * 400)}` : `${TIER[index]} ${DIVISIONS[Math.floor((height % 400) / 100)]}`
}

/** Com os pontos dentro da divisão, para o valor em foco. */
export const heightText = (height: number) => (height >= APEX * 400 ? heightName(height) : `${heightName(height)}, ${height % 100} PdL`)

export const kdaText = (s: Report['summary']) => (s.kda !== null ? one(s.kda) : s.games && s.kills + s.assists ? 'Perfeito' : '—')

export function ago(then: number, now = Date.now()) {
  const minutes = Math.max(0, Math.floor((now - then) / 60_000))
  if (minutes < 1) return 'agora'
  if (minutes < 60) return `há ${minutes} min`
  if (minutes < 48 * 60) return `há ${Math.floor(minutes / 60)} h`
  return `há ${Math.floor(minutes / 1440)} dias`
}

/** Marcas redondas que cobrem os valores, para o eixo. */
export function ticks(min: number, max: number, least = 0, wanted = 4) {
  if (min === max) max = min + 1
  const rough = (max - min) / wanted
  const power = 10 ** Math.floor(Math.log10(rough))
  const step = Math.max(least, [1, 2, 5, 10].map(n => n * power).find(n => n >= rough)!)
  const first = Math.floor(min / step)
  const last = Math.ceil(max / step)
  return Array.from({ length: last - first + 1 }, (_, i) => Number(((first + i) * step).toFixed(6)))
}
