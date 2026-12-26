import { type KeyboardEvent, type PointerEvent, useState } from 'react'
import { ticks } from './format'

export interface Dot { key: string; label: string; value: number; /** Linha separada dos pontos, como a média móvel. */ line?: number; win?: boolean }

const W = 640
const H = 220
const LEFT = 78
const RIGHT = 14
const TOP = 12
const BOTTOM = 26

/**
 * Uma medida ao longo do tempo. A linha é a série; os pontos, cada partida: cheio na vitória, vazado na derrota.
 * O valor em foco aparece no cabeçalho, com ponteiro ou setas, e a tabela repete tudo.
 */
export function Chart({ title, dots, format, axis = format, least, valueName, lineName }: { title: string; dots: Dot[]; format: (n: number) => string; /** Nome das marcas do eixo, quando difere do valor. */ axis?: (n: number) => string; /** Menor distância entre marcas. Com ela, o eixo não começa no zero. */ least?: number; valueName: string; lineName?: string }) {
  const [active, setActive] = useState<number | null>(null)
  const height = (d: Dot) => d.line ?? d.value
  const all = dots.flatMap(d => [d.value, height(d)])
  const marks = ticks(least ? Math.min(...all) : 0, Math.max(...all), least)
  const [low, high] = [marks[0]!, marks.at(-1)!]
  const x = (i: number) => LEFT + (dots.length > 1 ? i / (dots.length - 1) : 0.5) * (W - LEFT - RIGHT)
  const y = (n: number) => TOP + (1 - (n - low) / (high - low)) * (H - TOP - BOTTOM)
  const shown = dots[active ?? dots.length - 1]
  const hasGames = dots[0]?.win !== undefined
  if (!shown) return null

  const point = (event: PointerEvent<SVGSVGElement>) => {
    const box = event.currentTarget.getBoundingClientRect()
    const at = ((event.clientX - box.left) / box.width * W - LEFT) / (W - LEFT - RIGHT)
    setActive(Math.min(dots.length - 1, Math.max(0, Math.round(at * (dots.length - 1)))))
  }
  const key = (event: KeyboardEvent) => {
    const now = active ?? dots.length - 1
    const next = { ArrowLeft: now - 1, ArrowRight: now + 1, Home: 0, End: dots.length - 1 }[event.key]
    if (next === undefined) return
    event.preventDefault()
    setActive(Math.min(dots.length - 1, Math.max(0, next)))
  }
  return (
    <figure className="chart">
      <figcaption>
        <strong>{title}</strong>
        <output><b>{format(shown.value)}</b> {shown.label}{shown.win !== undefined && `, ${shown.win ? 'vitória' : 'derrota'}`}{shown.line !== undefined && <span className="muted"> · {lineName} {format(shown.line)}</span>}</output>
      </figcaption>
      <div className="plot" tabIndex={0} role="group" aria-label={`Gráfico: ${title}. Use as setas para percorrer.`} onKeyDown={key} onBlur={() => setActive(null)}>
        <svg viewBox={`0 0 ${W} ${H}`} onPointerMove={point} onPointerLeave={() => setActive(null)} aria-hidden>
          {marks.map(m => (
            <g key={m}><line className="mark" x1={LEFT} x2={W - RIGHT} y1={y(m)} y2={y(m)} /><text x={LEFT - 8} y={y(m) + 4} textAnchor="end">{axis(m)}</text></g>
          ))}
          {active !== null && <line className="cross" x1={x(active)} x2={x(active)} y1={TOP} y2={H - BOTTOM} />}
          <polyline className="line" points={dots.map((d, i) => `${x(i)},${y(height(d))}`).join(' ')} />
          {hasGames && dots.map((d, i) => <circle key={d.key} className="dot" data-win={d.win} data-on={i === active} cx={x(i)} cy={y(d.value)} r={i === active ? 6 : 4} />)}
          {!hasGames && <circle className="tail" cx={x(active ?? dots.length - 1)} cy={y(height(shown))} r={5} />}
          <text x={LEFT} y={H - 6}>{dots[0]!.label}</text>
          {dots.length > 1 && <text x={W - RIGHT} y={H - 6} textAnchor="end">{dots.at(-1)!.label}</text>}
        </svg>
      </div>
      {hasGames && <p className="legend"><span data-key="win" /> Vitória <span data-key="loss" /> Derrota <span data-key="line" /> {lineName}</p>}
      <details>
        <summary>Ver em tabela</summary>
        <table>
          <thead><tr><th>Quando</th><th>{valueName}</th>{hasGames && <><th>{lineName}</th><th>Resultado</th></>}</tr></thead>
          <tbody>{dots.map(d => <tr key={d.key}><td>{d.label}</td><td>{format(d.value)}</td>{hasGames && <><td>{format(d.line!)}</td><td>{d.win ? 'Vitória' : 'Derrota'}</td></>}</tr>)}</tbody>
        </table>
      </details>
    </figure>
  )
}
