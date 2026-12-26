import type { ReactNode } from 'react'
import { Art } from './art'
import { CLASSES, ROLE, RUNE } from './format'
import { Icon } from './icons'
import type { Role } from './types'

/** Faixa de um jogador: a mesma peça na seleção, no carregamento e no resultado. */
export function Banner({ champion, skin = 0, side, title, detail, active, intent, me, role, spells, rune, emblem, note, overlay, children }: {
  champion?: string | null
  skin?: number
  side: 'ally' | 'foe'
  title: string
  detail: string
  active?: boolean
  /** Campeão só pretendido, ainda não confirmado. */
  intent?: boolean
  me?: boolean
  role?: Role
  spells?: string[]
  /** Página de runas. */
  rune?: string
  /** Classe do campeão, na moldura do topo. */
  emblem?: string
  note?: string
  /** Por cima de tudo, como as medalhas de honra. */
  overlay?: ReactNode
  children?: ReactNode
}) {
  const kind = CLASSES.find(([tag]) => tag === emblem)
  return (
    <li className="banner" data-side={side} data-active={active} data-intent={intent} data-me={me}>
      <span className="banner-shape">{champion && <Art key={champion} kind="tiles" id={champion} skin={skin} />}</span>
      {kind && (
        <span className="emblem" role="img" aria-label={kind[1]} title={kind[1]}>
          <svg viewBox="0 0 80 30" aria-hidden><path d="M27 15 14 8 2 9l8 4-3 4 9 1-1 4 12-3M53 15l13-7 12 1-8 4 3 4-9 1 1 4-12-3" /><path className="seat" d="M40 1 54 15 40 29 26 15z" /></svg>
          <Icon name={kind[2]} />
        </span>
      )}
      {spells && <span className="banner-spells">{spells.map(id => <Art key={id} kind="spell" id={id} />)}</span>}
      {children}
      <span className="banner-text"><strong>{title}</strong><small>{detail}</small>{note && <em>{note}</em>}</span>
      {rune && <span className="rune" role="img" aria-label={`Runas: ${rune}`} title={`Runas: ${rune}`}><Icon name={RUNE[rune] ?? 'conqueror'} /></span>}
      {role && <span className="banner-role" title={ROLE[role]}><Icon name={role} /></span>}
      {overlay}
    </li>
  )
}
