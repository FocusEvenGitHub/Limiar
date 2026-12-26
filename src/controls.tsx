import { type ReactNode, useEffect, useRef, useState } from 'react'
import { flushSync } from 'react-dom'
import { Icon, type IconName } from './icons'

/** Movimento reduzido, pelos ajustes ou pelo sistema. O mesmo critério do fim de styles.css. */
export const reduced = () => {
  const motion = document.documentElement.dataset.motion
  return motion === 'reduced' || (motion !== 'full' && matchMedia('(prefers-reduced-motion: reduce)').matches)
}

export interface Choice<T extends string> { value: T; label: string; icon?: IconName }

/** Seletor visual. `bare`: só o ícone, com o nome na dica e para leitores de tela. */
export function Choices<T extends string>({ label, options, value, onChange, disabled, bare }: { label: string; options: Choice<T>[]; value: T; onChange: (value: T) => void; disabled?: boolean; bare?: boolean }) {
  return (
    <div className="choices" role="group" aria-label={label}>
      {options.map(o => (
        <button key={o.value} type="button" aria-pressed={o.value === value} aria-label={bare ? o.label : undefined} data-tip={bare ? o.label : undefined} disabled={disabled} onClick={() => onChange(o.value)}>
          {o.icon && <Icon name={o.icon} />}{!bare && o.label}
        </button>
      ))}
    </div>
  )
}

const LEAVE_MS = 220

/** Mantém o último conteúdo na tela enquanto ele sai. Saindo, já não recebe foco, clique nem leitura. */
export function Presence({ children }: { children: ReactNode }) {
  const shown = Boolean(children)
  const [gone, setGone] = useState(!shown)
  const last = useRef(children)
  if (shown) last.current = children
  useEffect(() => {
    if (shown) return setGone(false)
    const id = setTimeout(() => setGone(true), reduced() ? 0 : LEAVE_MS)
    return () => clearTimeout(id)
  }, [shown])
  if (!shown && gone) return null
  return <div className="presence" data-leaving={!shown || undefined} inert={!shown} aria-hidden={!shown || undefined}>{last.current}</div>
}

/** Antes de recolher algo aberto dentro de `area`, devolve o foco ao botão que o abriu. */
export const refocus = (area: HTMLElement) => area.querySelector<HTMLElement>('[aria-expanded=true]')?.focus()

let turns = 0

/** Troca de página ou de etapa da partida: a tela antiga sai por cima da nova. Sem suporte no navegador, a troca é direta. */
export function turn(update: () => void, kind: 'page' | 'phase' = 'page') {
  if (!document.startViewTransition || document.hidden || reduced()) return update()
  const root = document.documentElement
  const mine = ++turns
  root.dataset.turn = kind
  const transition = document.startViewTransition(() => flushSync(update))
  // Uma troca interrompida por outra é normal, não um erro.
  transition.ready.catch(() => undefined)
  void transition.finished.catch(() => undefined).then(() => { if (mine === turns) delete root.dataset.turn })
}
