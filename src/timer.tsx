import { useEffect, useMemo, useState } from 'react'
import { clock } from './format'

/** Conta até `until` ou desde `since`. Atualiza um texto por segundo; a barra é animada só por CSS. */
export function Timer({ since, until }: { since?: number; until?: number }) {
  const seconds = () => (until ? Math.ceil((until - Date.now()) / 1000) : Math.floor((Date.now() - (since ?? 0)) / 1000))
  const [value, setValue] = useState(seconds)
  useEffect(() => {
    setValue(seconds())
    const id = setInterval(() => setValue(seconds()), 1000)
    return () => clearInterval(id)
  }, [since, until])
  return <span className="timer" role="timer">{clock(value)}</span>
}

export function Percent({ from, to }: { from: number; to: number }) {
  const now = () => Math.min(100, Math.max(0, Math.round(((Date.now() - from) / (to - from)) * 100)))
  const [value, setValue] = useState(now)
  useEffect(() => {
    const id = setInterval(() => setValue(now()), 250)
    return () => clearInterval(id)
  }, [from, to])
  return <>{value}%</>
}

/** Desliza por CSS. Com movimento reduzido, a animação não roda e a barra anda pelo valor de cada segundo. */
export function TimeBar({ from, to }: { from: number; to: number }) {
  const left = () => Math.min(1, Math.max(0, (to - Date.now()) / (to - from)))
  const [value, setValue] = useState(left)
  // Fixo até o prazo mudar: recalcular a cada segundo aceleraria a animação.
  const timing = useMemo(() => ({ animationDuration: `${to - from}ms`, animationDelay: `${from - Date.now()}ms` }), [from, to])
  useEffect(() => {
    setValue(left())
    const id = setInterval(() => setValue(left()), 1000)
    return () => clearInterval(id)
  }, [from, to])
  return <span className="timebar" aria-hidden><span key={to} style={{ ...timing, '--left': value } as React.CSSProperties} /></span>
}
