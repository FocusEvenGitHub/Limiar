import type { ReactNode } from 'react'
import { Art } from './art'

/** Faixa de um jogador: a mesma peça na seleção, no carregamento e no resultado. */
export function Banner({ champion, skin = 0, side, title, detail, active, me, children }: {
  champion?: string | null
  skin?: number
  side: 'ally' | 'foe'
  title: string
  detail: string
  active?: boolean
  me?: boolean
  children?: ReactNode
}) {
  return (
    <li className="banner" data-side={side} data-active={active} data-me={me}>
      <span className="banner-shape">{champion && <Art key={champion} kind="tiles" id={champion} skin={skin} />}</span>
      {children}
      <span className="banner-text"><strong>{title}</strong><small>{detail}</small></span>
    </li>
  )
}
