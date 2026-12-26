import { useState } from 'react'
import { Art } from '../art'
import { Banner } from '../banner'
import { ROLE, matches } from '../format'
import { TeamChat } from '../social'
import { act, champion, useStore } from '../store'
import { TimeBar, Timer } from '../timer'
import type { ChampionSelect } from '../types'

const TAGS: Record<string, string> = { Fighter: 'Lutador', Tank: 'Tanque', Mage: 'Mago', Assassin: 'Assassino', Marksman: 'Atirador', Support: 'Suporte' }

export function Select({ select: s }: { select: ChampionSelect }) {
  const me = s.slots[s.me]!
  const locked = champion(me.champion)
  const hover = champion(s.hover)
  const banning = s.step === 'ban'
  const myTurn = banning ? !s.myBan : s.step === 'pick' && s.active === s.me
  const title = banning
    ? s.myBan ? `Você baniu ${champion(s.myBan)?.name}` : 'Escolha um banimento'
    : s.step === 'final' ? 'Últimos ajustes' : myTurn ? 'Sua vez de escolher' : locked ? 'Aguardando os outros' : 'Prepare sua escolha'
  return (
    <section className="select">
      <Bans select={s} from={0} label="Banidos pelo seu time" />
      <Bans select={s} from={5} label="Banidos pelos adversários" />
      <div className="side"><Team select={s} from={0} label="Seu time" /><TeamChat id={s.chat} /></div>
      <div className="select-main">
        <header>
          <h1 tabIndex={-1} aria-live="polite">{title}</h1>
          <Timer until={s.endsAt} />
          <TimeBar from={s.startedAt} to={s.endsAt} />
        </header>
        <div className="subject">
          {(locked ?? hover) && <p><strong>{(locked ?? hover)!.name}</strong>{(locked ?? hover)!.title}</p>}
        </div>
        {locked ? <Loadout select={s} /> : <Picker select={s} />}
        {!locked && (
          <button
            className="primary huge"
            disabled={!myTurn || !hover}
            onClick={() => hover && void act({ type: banning ? 'ban' : 'pick', champion: hover.id })}
          >
            {!hover ? 'Selecione um campeão' : banning ? `Banir ${hover.name}` : myTurn ? `Confirmar ${hover.name}` : 'Aguarde sua vez'}
          </button>
        )}
      </div>
      <div className="side"><Team select={s} from={5} label="Adversários" /></div>
    </section>
  )
}

function Bans({ select: s, from, label }: { select: ChampionSelect; from: number; label: string }) {
  const bans = s.bans.slice(from, from + 5)
  return (
    <ul className="bans" data-side={from ? 'foe' : 'ally'} aria-label={label}>
      {Array.from({ length: 5 }, (_, i) => {
        // O próprio banimento aparece na hora; os demais, quando todos terminam.
        const id = bans[i] ?? (from + i === s.me ? s.myBan : null)
        const name = champion(id)?.name
        return <li key={i} title={name}>{id && <><Art kind="tiles" id={id} /><span className="sr">{name}</span></>}</li>
      })}
    </ul>
  )
}

function Team({ select: s, from, label }: { select: ChampionSelect; from: number; label: string }) {
  return (
    <ul className="team" aria-label={label}>
      {s.slots.slice(from, from + 5).map((slot, i) => {
        const cell = from + i
        const active = s.active === cell
        return (
          <Banner
            key={cell} side={from ? 'foe' : 'ally'} champion={slot.champion} skin={slot.skin} active={active} me={s.me === cell}
            title={champion(slot.champion)?.name ?? (active ? 'Escolhendo…' : ROLE[slot.role])} detail={slot.name}
          />
        )
      })}
    </ul>
  )
}

function Picker({ select: s }: { select: ChampionSelect }) {
  const champions = useStore(state => state.catalog.champions)
  const [query, setQuery] = useState('')
  const [tag, setTag] = useState('')
  const taken = new Set([...s.bans, s.myBan, ...s.slots.map(slot => slot.champion)])
  const found = champions.filter(c => (!tag || c.tags.includes(tag)) && matches(c.name, query))
  return (
    <div className="picker">
      <div className="filters">
        <input type="search" value={query} onChange={e => setQuery(e.target.value)} placeholder="Buscar campeão" aria-label="Buscar campeão" />
        <select value={tag} onChange={e => setTag(e.target.value)} aria-label="Filtrar por classe">
          <option value="">Todas as classes</option>
          {Object.entries(TAGS).map(([key, label]) => <option key={key} value={key}>{label}</option>)}
        </select>
      </div>
      <ul className="grid">
        {found.map(c => (
          <li key={c.id}>
            <button disabled={taken.has(c.id)} aria-pressed={s.hover === c.id} onClick={() => void act({ type: 'hover', champion: c.id })}>
              <Art kind="tiles" id={c.id} /><span>{c.name}</span>
            </button>
          </li>
        ))}
      </ul>
      {!found.length && <p className="muted">Nenhum campeão encontrado. Tente outro nome ou classe.</p>}
    </div>
  )
}

function Loadout({ select: s }: { select: ChampionSelect }) {
  const spells = useStore(state => state.catalog.spells)
  const me = s.slots[s.me]!
  const setSpell = (index: 0 | 1, id: string) => {
    const other = s.spells[1 - index]!
    // Repetir um feitiço troca os dois de lugar.
    const swapped = other === id ? s.spells[index] : other
    void act({ type: 'setSpells', spells: index === 0 ? [id, swapped] : [swapped, id] })
  }
  return (
    <div className="loadout">
      <ul className="skins" aria-label="Visuais">
        {champion(me.champion)?.skins.map(skin => (
          <li key={skin.num}>
            <button aria-pressed={me.skin === skin.num} onClick={() => void act({ type: 'setSkin', skin: skin.num })}>
              <Art kind="tiles" id={me.champion!} skin={skin.num} /><span>{skin.name}</span>
            </button>
          </li>
        ))}
      </ul>
      <div className="setup">
        {([0, 1] as const).map(i => (
          <label key={i}>{i ? 'Segundo feitiço' : 'Primeiro feitiço'}
            <span className="with-icon">
              <Art kind="spell" id={s.spells[i]} />
              <select value={s.spells[i]} onChange={e => setSpell(i, e.target.value)}>
                {spells.map(spell => <option key={spell.id} value={spell.id}>{spell.name}</option>)}
              </select>
            </span>
          </label>
        ))}
        <label>Página de runas
          <select value={s.runePage} onChange={e => void act({ type: 'setRunes', page: e.target.value })}>
            {s.runePages.map(page => <option key={page}>{page}</option>)}
          </select>
        </label>
      </div>
    </div>
  )
}
