import { useEffect, useRef, useState } from 'react'
import { Art } from '../art'
import { Avatar } from '../avatar'
import { Banner } from '../banner'
import { Emote, emoteOf } from '../emote'
import { CLASSES, ROLE, RUNE, matches } from '../format'
import { Icon } from '../icons'
import { LANES, plays } from '../roles'
import { TeamChat } from '../social'
import { act, champion, skinName, useLoad, useStore } from '../store'
import { TimeBar, Timer } from '../timer'
import { get } from '../transport'
import type { ChampionSelect, Role } from '../types'

export function Select({ select: s }: { select: ChampionSelect }) {
  const me = s.slots[s.me]!
  const locked = champion(me.champion)
  const hover = champion(me.hover)
  const banning = s.step === 'ban'
  const myTurn = banning ? !s.myBan : s.step === 'pick' && s.active === s.me
  const picking = s.step === 'pick' && s.active !== null ? s.slots[s.active] : undefined
  const title = banning
    ? s.myBan ? `Você baniu ${champion(s.myBan)?.name}` : 'Escolha um banimento'
    : s.step === 'final' ? 'Últimos ajustes' : myTurn ? 'Sua vez de escolher' : locked ? 'Aguardando os outros' : 'Prepare sua escolha'
  return (
    <section className="select">
      <header className="select-top">
        {s.banning ? <Bans select={s} from={0} label="Banidos pelo seu time" /> : <span />}
        <div>
          <span>
            <h1 tabIndex={-1} aria-live="polite">{title}</h1>
            {picking && !myTurn && <small>{picking.name} está escolhendo</small>}
          </span>
          {picking && <span className="turn" data-side={s.active! < 5 ? 'ally' : 'foe'}><Icon name="chevron" /></span>}
          <Timer until={s.endsAt} />
        </div>
        {s.banning ? <Bans select={s} from={5} label="Banidos pelos adversários" /> : <span />}
        <TimeBar from={s.startedAt} to={s.endsAt} />
      </header>
      <div className="side"><Team select={s} from={0} label="Seu time" /><TeamChat id={s.chat} /></div>
      <div className="select-main">
        {locked ? <Loadout select={s} /> : (
          <>
            <Picker select={s} />
            <button
              className="primary huge"
              disabled={!myTurn || !hover}
              onClick={() => hover && void act({ type: banning ? 'ban' : 'pick', champion: hover.id })}
            >
              {!hover ? 'Selecione um campeão' : banning ? `Banir ${hover.name}` : myTurn ? `Confirmar ${hover.name}` : 'Aguarde sua vez'}
            </button>
          </>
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
        return <li key={i} title={name}>{id ? <><Art kind="tiles" id={id} /><span className="sr">{name}</span></> : <Icon name="helm" />}</li>
      })}
    </ul>
  )
}

/** Por quanto tempo um emote vale para a faixa. A animação dura o mesmo. */
const EMOTE_MS = 4000

function Team({ select: s, from, label }: { select: ChampionSelect; from: number; label: string }) {
  const messages = useStore(state => state.view!.messages)
  // Só o último de cada pessoa, e só o recente: reabrir a janela não repete os antigos.
  const emote = (name: string) => {
    const last = messages.findLast(m => m.friendId === s.chat && m.sender === name)
    return last && emoteOf(last.text) && Date.now() - last.sentAt < EMOTE_MS ? <span key={last.id} className="pop" aria-hidden><Emote name={emoteOf(last.text)!} /></span> : null
  }
  return (
    <ul className="team" aria-label={label}>
      {s.slots.slice(from, from + 5).map((slot, i) => {
        const cell = from + i
        const active = s.active === cell
        return slot.empty ? <li key={cell} className="vacant" aria-hidden /> : (
          <Banner
            key={cell} side={from ? 'foe' : 'ally'} champion={slot.champion ?? (s.step === 'pick' ? slot.hover : null)} intent={!slot.champion} skin={slot.skin} active={active} me={s.me === cell}
            role={slot.role}
            spells={s.me === cell ? s.spells : undefined} title={champion(slot.champion)?.name ?? (s.step === 'pick' && slot.hover ? `${champion(slot.hover)?.name}?` : active ? 'Escolhendo…' : ROLE[slot.role])} detail={slot.name}
          >{from === 0 && emote(slot.name)}</Banner>
        )
      })}
    </ul>
  )
}

function Picker({ select: s }: { select: ChampionSelect }) {
  const champions = useStore(state => state.catalog.champions)
  const owned = useLoad(() => get('collection'))
  const me = s.slots[s.me]!
  const [query, setQuery] = useState('')
  const [tag, setTag] = useState('')
  const [role, setRole] = useState<Role | null>(null)
  const taken = new Set([...s.bans, s.myBan, ...s.slots.map(slot => slot.champion)])
  const found = champions.filter(c => (s.free || s.step === 'ban' || owned?.champions.includes(c.id)) && (!tag || c.tags.includes(tag)) && (!role || plays(c.id, role)) && matches(c.name, query))
  const wanted = (id: string) => s.slots.slice(0, 5).find((slot, i) => s.step === 'pick' && i !== s.me && !slot.champion && slot.hover === id)?.name
  const hover = (id?: string) => { if (id) void act({ type: 'hover', champion: id }) }
  return (
    <div className="picker">
      <label className="search" data-filled={query !== ''}>
        <Icon name="search" />
        <span aria-hidden>{CLASSES.find(([key]) => key === tag)?.[1] ?? 'Todos os campeões'}</span>
        <input type="search" value={query} onChange={e => setQuery(e.target.value)} onKeyDown={e => { if (e.key === 'Enter') hover(found.find(c => !taken.has(c.id))?.id) }} placeholder="Buscar campeão" aria-label="Buscar campeão" />
      </label>
      <div className="classes lanes" role="group" aria-label="Filtrar por função">
        {LANES.map(lane => (
          <button key={lane} title={ROLE[lane]} aria-label={ROLE[lane]} aria-pressed={role === lane} onClick={() => setRole(role === lane ? null : lane)}><Icon name={lane} /></button>
        ))}
      </div>
      <div className="classes" role="group" aria-label="Filtrar por classe">
        {CLASSES.map(([key, label, icon]) => (
          <button key={key} title={label} aria-label={label} aria-pressed={tag === key} onClick={() => setTag(tag === key ? '' : key)}><Icon name={icon} /></button>
        ))}
      </div>
      {found.length > 0 && <ul className="grid">
        {found.map(c => (
          <li key={c.id}>
            <button disabled={taken.has(c.id)} aria-pressed={me.hover === c.id} title={wanted(c.id) && `${wanted(c.id)} pretende este campeão`} onClick={() => hover(c.id)}>
              {wanted(c.id) && <Avatar name={wanted(c.id)!} />}
              <Art kind="tiles" id={c.id} /><span>{c.name}</span>
            </button>
          </li>
        ))}
      </ul>}
      {!found.length && owned && (
        <p className="muted">{s.free || s.step === 'ban' ? 'Nenhum campeão encontrado.' : 'Nenhum campeão seu com esse nome ou filtro.'}{' '}
          <button className="quiet" onClick={() => { setQuery(''); setTag(''); setRole(null) }}>Limpar filtros</button>
        </p>
      )}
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
  const owned = useLoad(() => get('collection'))
  const skins = champion(me.champion)?.skins.filter(skin => !skin.num || owned?.skins.includes(`${me.champion}:${skin.num}`)) ?? []
  const index = skins.findIndex(skin => skin.num === me.skin)
  const wear = (skin?: { num: number }) => { if (skin) void act({ type: 'setSkin', skin: skin.num }) }
  const current = useRef<HTMLLIElement>(null)
  useEffect(() => { void current.current?.scrollIntoView({ block: 'nearest', inline: 'center' }) }, [me.skin])
  return (
    <>
      <svg className="ring" viewBox="0 0 200 200" aria-hidden><circle cx="100" cy="100" r="97" /><circle cx="100" cy="100" r="82" /></svg>
      <h2>{skinName(me.champion!, me.skin)}</h2>
      <div className="skins">
        <button aria-label="Visual anterior" disabled={index <= 0} onClick={() => wear(skins[index - 1])}><Icon name="chevron" /></button>
        <ul aria-label="Visuais">
          {skins.map(skin => (
            <li key={skin.num} ref={me.skin === skin.num ? current : undefined}>
              <button title={skin.name} aria-label={skin.name} aria-pressed={me.skin === skin.num} onClick={() => wear(skin)}><Art kind="tiles" id={me.champion!} skin={skin.num} /></button>
            </li>
          ))}
        </ul>
        <button aria-label="Próximo visual" disabled={index === skins.length - 1} onClick={() => wear(skins[index + 1])}><Icon name="chevron" /></button>
      </div>
      <div className="loadout">
        <span className="rune"><Icon name={RUNE[s.runePage] ?? 'conqueror'} /></span>
        <select aria-label="Página de runas" value={s.runePage} onChange={e => void act({ type: 'setRunes', page: e.target.value })}>
          {s.runePages.map(page => <option key={page} value={page}>Runas: {page}</option>)}
        </select>
        {([0, 1] as const).map(i => (
          <label key={i} title={spells.find(spell => spell.id === s.spells[i])?.name}>
            <Art kind="spell" id={s.spells[i]} />
            <select aria-label={i ? 'Segundo feitiço' : 'Primeiro feitiço'} value={s.spells[i]} onChange={e => setSpell(i, e.target.value)}>
              {spells.map(spell => <option key={spell.id} value={spell.id}>{spell.name}</option>)}
            </select>
          </label>
        ))}
      </div>
    </>
  )
}
