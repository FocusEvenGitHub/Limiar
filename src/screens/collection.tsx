import { useState } from 'react'
import { Art } from '../art'
import { matches } from '../format'
import { saveSettings, useLoad, useStore } from '../store'
import { get } from '../transport'

export default function Collection() {
  const catalog = useStore(s => s.catalog)
  const collection = useLoad(() => get('collection'))
  const backdrop = useStore(s => s.settings.backdrop)
  const [query, setQuery] = useState('')
  const [open, setOpen] = useState<string | null>(null)
  const [all, setAll] = useState(false)
  if (!collection) return null
  const owned = new Set(collection.champions)
  const skins = new Set(collection.skins)
  const detail = catalog.champions.find(c => c.id === open)
  if (detail) return (
    <section className="page">
      <button className="quiet" onClick={() => setOpen(null)}>Voltar à coleção</button>
      <h1 tabIndex={-1}>{detail.name}</h1>
      <p className="muted">{detail.title}. Clique em um visual para usá-lo como fundo da Home.</p>
      <ul className="gallery">
        {detail.skins.map(s => (
          <li key={s.num}>
            <button aria-pressed={backdrop === `${detail.id}:${s.num}`} onClick={() => void saveSettings({ backdrop: `${detail.id}:${s.num}` })}>
              <Art kind="loading" id={detail.id} skin={s.num} /><span>{s.name}{skins.has(`${detail.id}:${s.num}`) && <small> na sua mochila</small>}</span>
            </button>
          </li>
        ))}
      </ul>
    </section>
  )
  return (
    <section className="page">
      <h1 tabIndex={-1}>Coleção</h1>
      <p className="muted">Você tem {owned.size} de {catalog.champions.length} campeões e {skins.size} {skins.size === 1 ? 'visual' : 'visuais'}. Os outros estão na Loja.</p>
      <div className="tabs">
        <button aria-pressed={!all} onClick={() => setAll(false)}>Minha mochila</button>
        <button aria-pressed={all} onClick={() => setAll(true)}>Todos</button>
      </div>
      <input type="search" value={query} onChange={e => setQuery(e.target.value)} placeholder="Buscar campeão" aria-label="Buscar campeão" />
      <ul className="grid">
        {catalog.champions.filter(c => (all || owned.has(c.id)) && matches(c.name, query)).map(c => (
          <li key={c.id} data-owned={owned.has(c.id)}>
            <button onClick={() => setOpen(c.id)}><Art kind="tiles" id={c.id} /><span>{c.name}{!owned.has(c.id) && <small> não obtido</small>}</span></button>
          </li>
        ))}
      </ul>
    </section>
  )
}
