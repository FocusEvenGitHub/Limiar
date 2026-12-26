import type { ReactNode } from 'react'
import { Art } from './art'
import { ROLE } from './format'
import { Icon } from './icons'
import type { Role } from './types'

/** Faixa de um jogador: a mesma peça na seleção, no carregamento e no resultado. */
export function Banner({ champion, skin = 0, side, title, detail, active, intent, me, role, spells, note, children }: {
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
  note?: string
  children?: ReactNode
}) {
  return (
    <li className="banner" data-side={side} data-active={active} data-intent={intent} data-me={me}>
      <span className="banner-shape">{champion && <Art key={champion} kind="tiles" id={champion} skin={skin} />}</span>
      {spells && <span className="banner-spells">{spells.map(id => <Art key={id} kind="spell" id={id} />)}</span>}
      {children}
      <span className="banner-text"><strong>{title}</strong><small>{detail}</small>{note && <em>{note}</em>}</span>
      {role && <span className="banner-role" title={ROLE[role]}><Icon name={role} /></span>}
    </li>
  )
}
