import { useEffect, useState } from 'react'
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

export function TimeBar({ from, to }: { from: number; to: number }) {
  return (
    <span className="timebar" aria-hidden>
      <span key={to} style={{ animationDuration: `${to - from}ms`, animationDelay: `${from - Date.now()}ms` }} />
    </span>
  )
}
