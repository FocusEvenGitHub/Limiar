import { type FormEvent, type ReactNode, useEffect, useRef, useState } from 'react'
import { Art } from '../art'
import { Choices, Presence } from '../controls'
import { clock } from '../format'
import type * as Api from './api'
import { faultOf, forget, matches, profile, status, timeline } from './api'
import { Chart } from './chart'
import { QUEUE, ago, heightName, heightText, kdaText, one, or, percent, rankHeight, rankName, whole } from './format'
import './analytics.css'

const STEP = 5
const LIMIT = 20
const day = new Intl.DateTimeFormat('pt-BR', { day: '2-digit', month: '2-digit' })
const moment = new Intl.DateTimeFormat('pt-BR', { dateStyle: 'short', timeStyle: 'short' })

interface Shown { who: Api.Who; profile: Api.Profile; page: Api.Matches | null; queue: Api.Queue | '' }
/** A última consulta fica na janela enquanto ela estiver aberta. Não se liga à conta do Limiar. */
let last: Shown | null = null

export default function Analytics() {
  const [service, setService] = useState<Api.Status | null>(null)
  const [off, setOff] = useState<Api.Fault | null>(null)
  const [riotId, setRiotId] = useState(last?.who.riotId ?? '')
  const [server, setServer] = useState(last?.who.server ?? 'br1')
  const [shown, setShown] = useState<Shown | null>(last)
  const [fault, setFault] = useState<Api.Fault | null>(null)
  const [busy, setBusy] = useState(false)
  // Só a consulta mais nova pode mexer na tela.
  const turn = useRef(0)
  useEffect(() => { last = shown }, [shown])
  useEffect(() => () => { turn.current++ }, [])

  const connect = () => status().then(s => { setService(s); setOff(null) }, e => setOff(faultOf(e)))
  useEffect(() => { void connect() }, [])

  /** Pede as partidas em blocos: as primeiras aparecem antes de as últimas chegarem. */
  async function load(base: Shown, from: number) {
    const mine = ++turn.current
    setBusy(true)
    setFault(null)
    try {
      for (let count = from; ; count += STEP) {
        const page = await matches(base.who, base.queue, count)
        if (mine !== turn.current) return
        setShown({ ...base, page })
        if (page.fault) throw page.fault
        if (page.checked >= Math.min(LIMIT, page.total)) break
      }
    } catch (error) {
      if (mine === turn.current) setFault(faultOf(error))
    }
    if (mine === turn.current) setBusy(false)
  }

  async function search(who: Api.Who) {
    const mine = ++turn.current
    setBusy(true)
    setFault(null)
    try {
      const found = await profile(who)
      if (mine !== turn.current) return
      const next: Shown = { who, profile: found, page: null, queue: '' }
      setShown(next)
      await load(next, STEP)
    } catch (error) {
      if (mine !== turn.current) return
      setFault(faultOf(error))
      setBusy(false)
    }
  }

  const submit = (event: FormEvent) => { event.preventDefault(); void search({ riotId, server }) }
  const pick = (queue: Api.Queue | '') => { if (shown) void load({ ...shown, queue }, shown.page?.checked || STEP) }
  const retry = () => {
    if (shown && shown.who.riotId === riotId && shown.who.server === server) void load(shown, Math.min(LIMIT, (shown.page?.checked ?? 0) + STEP))
    else void search({ riotId, server })
  }
  const erase = async () => {
    if (!shown) return
    turn.current++
    await forget(shown.who).then(() => { setShown(null); setFault(null) }, e => setFault(faultOf(e)))
    setBusy(false)
  }

  return (
    <section className="page analytics">
      <h1 tabIndex={-1}>Análise</h1>
      {off ? (
        <div className="off">
          <p>{off.message}</p>
          <p className="muted">Ele guarda a chave da Riot fora do aplicativo, por isso roda separado. O resto do Limiar funciona sem ele, inclusive sem internet.</p>
          <button className="secondary" onClick={() => void connect()}>Tentar de novo</button>
        </div>
      ) : service && (
        <>
          <form className="lookup" onSubmit={submit}>
            <label>Riot ID <input value={riotId} onChange={e => setRiotId(e.target.value)} placeholder="Nome#TAG" required spellCheck={false} autoComplete="off" /></label>
            <label>Servidor
              <select value={server} onChange={e => setServer(e.target.value)}>{service.servers.map(s => <option key={s.id} value={s.id}>{s.name}</option>)}</select>
            </label>
            <button className="primary">Consultar</button>
          </form>
          <p className="muted">Qualquer pessoa pode consultar um perfil: encontrá-lo aqui não prova que ele seja seu. Nada disto muda a sua conta do Limiar.</p>
          {service.source === 'demo' && (
            <p className="notice">Modo de demonstração, com perfis inventados. Experimente{' '}
              {service.examples.map(e => <button key={e} className="quiet" onClick={() => { setRiotId(e); void search({ riotId: e, server }) }}>{e}</button>)}
            </p>
          )}
        </>
      )}
      {fault && <Trouble key={turn.current} fault={fault} retry={retry} />}
      {shown && <Result shown={shown} busy={busy} pick={pick} erase={() => void erase()} />}
      {busy && !shown && <p className="muted" role="status">Consultando…</p>}
    </section>
  )
}

/** Se a Riot pediu para esperar, conta o tempo e só então libera a nova tentativa. */
function Trouble({ fault, retry }: { fault: Api.Fault; retry: () => void }) {
  const [left, setLeft] = useState(fault.retryAfter ?? 0)
  useEffect(() => {
    if (!left) return
    const timer = setTimeout(() => setLeft(left - 1), 1000)
    return () => clearTimeout(timer)
  }, [left])
  const text = fault.code === 'limited' ? 'Limite de consultas atingido.' : fault.message
  return (
    <div className="trouble">
      <p role="alert">{text}</p>
      {!['invalid', 'notFound'].includes(fault.code) && <button className="secondary" disabled={left > 0} onClick={retry}>{left > 0 ? `Tentar de novo em ${left} s` : 'Tentar de novo'}</button>}
    </div>
  )
}

function Result({ shown: { who, profile, page, queue }, busy, pick, erase }: { shown: Shown; busy: boolean; pick: (queue: Api.Queue | '') => void; erase: () => void }) {
  const best = profile.mastery?.value[0]?.champion
  const old = [profile.summoner, profile.ranks, profile.mastery, page].some(part => part?.stale)
  const oldest = Math.min(...[profile.summoner, profile.ranks, profile.mastery, page].flatMap(part => (part ? [part.fetchedAt] : [])))
  return (
    <>
      <header className="who">
        {best && <Art kind="splash" id={best.key ?? best.name} />}
        <div>
          <h2>{profile.name} <small>#{profile.tag}</small></h2>
          <p>Nível {profile.summoner.value.level} · {profile.server}</p>
        </div>
        <div className="origin">
          <p><strong data-source={profile.source}>{profile.source === 'demo' ? 'Demonstração' : 'Dados da Riot Games'}</strong> {ago(oldest)}</p>
          {old && <p className="old">A atualização falhou. Estes são os últimos dados guardados.</p>}
          <button className="quiet" onClick={erase}>Apagar este perfil</button>
        </div>
      </header>
      <Ranks profile={profile} />
      <div className="tabs" role="group" aria-label="Fila">
        {(['', 'solo', 'flex', 'normal', 'aram'] as const).map(q => <button key={q} aria-pressed={queue === q} onClick={() => pick(q)}>{q ? QUEUE[q] : 'Todas'}</button>)}
      </div>
      <p className="muted" role="status">
        {!page ? 'Buscando as partidas…' : busy ? `Lidas ${page.checked} de ${Math.min(LIMIT, page.total)} partidas…` : `Entre as últimas ${page.checked} partidas. Personalizadas, Arena e modos especiais ficam fora.`}
      </p>
      {page && (page.games.length ? <Games key={queue} who={who} page={page} profile={profile} /> : !busy && <p>Nenhuma partida desta fila entre as mais recentes.</p>)}
      {page && !page.games.length && <Mastery profile={profile} />}
    </>
  )
}

function Ranks({ profile }: { profile: Api.Profile }) {
  const history = profile.rankHistory.flatMap(({ day: at, ranks }) => {
    const solo = ranks.find(r => r.queue === 'solo')
    const value = solo && rankHeight(solo)
    return solo && value != null ? [{ key: String(at), label: day.format(at), value }] : []
  })
  return (
    <div className="split">
      <div className="ranks">
        {(['solo', 'flex'] as const).map(queue => {
          const rank = profile.ranks?.value.find(r => r.queue === queue)
          return (
            <div key={queue}>
              <p>Ranqueada {QUEUE[queue].toLowerCase()}</p>
              <strong>{!profile.ranks ? 'Indisponível agora' : rank ? rankName(rank) : 'Sem classificação'}</strong>
              {rank && <p className="muted">{rank.points} PdL, {rank.wins} V e {rank.losses} D ({percent(rank.wins * 100 / Math.max(1, rank.wins + rank.losses))})</p>}
            </div>
          )
        })}
      </div>
      {history.length > 1
        ? <Chart title="Ranking solo/duo no tempo" dots={history} format={heightText} axis={heightName} least={100} valueName="Ranking" />
        : <p className="muted">A Riot só informa o ranking de hoje. O gráfico aparece quando o perfil for consultado em dias diferentes.</p>}
    </div>
  )
}

const MEASURES = [
  { id: 'kda', name: 'KDA', format: one },
  { id: 'cs', name: 'Farm por minuto', format: one },
  { id: 'damage', name: 'Dano por minuto', format: whole },
] as const

function Games({ who, page: { games, report }, profile }: { who: Api.Who; page: Api.Matches; profile: Api.Profile }) {
  const [measure, setMeasure] = useState<(typeof MEASURES)[number]>(MEASURES[0])
  const s = report.summary
  const dots = report.evolution.flatMap(p => {
    const m = p[measure.id]
    return m ? [{ key: p.id, label: `${day.format(p.playedAt)} ${p.champion}`, value: m.value, line: m.average, win: p.win }] : []
  })
  return (
    <>
      {s.games > 0 && (
        <>
          <div className="advance" role="img" aria-label={`Da mais antiga à mais nova: ${report.evolution.map(p => (p.win ? 'V' : 'D')).join(' ')}`}>
            {report.evolution.map(p => <span key={p.id} data-win={p.win} />)}
          </div>
          <dl className="figures">
            <Figure name="Vitórias" value={percent(s.winRate)} detail={`${s.wins} V e ${s.games - s.wins} D${s.small ? ', amostra pequena' : ''}`} />
            <Figure name="KDA" value={kdaText(s)} detail={`${s.kills} / ${s.deaths} / ${s.assists}`} />
            <Figure name="Farm por minuto" value={or(s.csPerMinute)} detail="Sem contar ARAM" />
            <Figure name="Participação" value={percent(s.participation)} detail="Dos abates do time" />
            <Figure name="Dano por minuto" value={or(s.damagePerMinute, whole)} detail="Em campeões" />
            <Figure name="Visão por minuto" value={or(s.visionPerMinute)} detail="Placar de visão" />
          </dl>
          <div className="split">
            <div>
              <h2>Evolução</h2>
              <Choices label="Medida" options={MEASURES.map(m => ({ value: m.id, label: m.name }))} value={measure.id} onChange={id => setMeasure(MEASURES.find(m => m.id === id)!)} />
              {dots.length ? <Chart title={measure.name} dots={dots} format={measure.format} valueName={measure.name} lineName="Média de 5" /> : <p className="muted">Esta medida não se aplica ao ARAM.</p>}
            </div>
            <div>
              <h2>Campeões</h2>
              <ul className="pool">
                {report.champions.map(c => (
                  <li key={c.id}>
                    <Art kind="tiles" id={c.key ?? c.name} />
                    <span>{c.name}<small>{times(c)}</small><i style={{ '--part': c.wins / Math.max(1, c.games) } as React.CSSProperties} aria-hidden /></span>
                    <span><b>{c.kda === null ? 'Perfeito' : one(c.kda)}</b><small>KDA</small></span>
                  </li>
                ))}
              </ul>
            </div>
          </div>
          <div className="split">
            <div>
              <h2>Itens e runas usados</h2>
              <p className="muted">O que apareceu nestas partidas, não uma recomendação.</p>
              <ul className="used">{report.items.map(i => <li key={i.id}><Art kind="item" id={String(i.id)} /><span>{i.name}<small>{times(i)}</small></span></li>)}</ul>
              <ul className="used runes">{report.runes.map(r => <li key={r.id}><span>{r.name}<small>{times(r)}</small></span></li>)}</ul>
            </div>
            <Mastery profile={profile} />
          </div>
        </>
      )}
      <h2>Partidas</h2>
      <ul className="games">{games.map(g => <Match key={g.id} who={who} game={g} />)}</ul>
    </>
  )
}

const times = (u: Api.Usage) => `${u.games} ${u.games === 1 ? 'partida' : 'partidas'}, ${u.wins} V`

function Figure({ name, value, detail }: { name: string; value: string; detail: string }) {
  return <div><dt>{name}</dt><dd><strong>{value}</strong><small>{detail}</small></dd></div>
}

function Mastery({ profile: { mastery } }: { profile: Api.Profile }) {
  return (
    <div>
      <h2>Maestria</h2>
      {!mastery ? <p className="muted">Indisponível agora.</p> : !mastery.value.length ? <p className="muted">Nenhum campeão com maestria.</p> : (
        <ul className="mastery">
          {mastery.value.slice(0, 8).map(m => (
            <li key={m.champion.id}><Art kind="tiles" id={m.champion.key ?? m.champion.name} /><b><span className="sr">Nível </span>{m.level}</b><span>{m.champion.name}<small>{whole(m.points)} pontos</small></span></li>
          ))}
        </ul>
      )}
    </div>
  )
}

function Match({ who, game: g }: { who: Api.Who; game: Api.Game }) {
  const [open, setOpen] = useState(false)
  const outcome = g.remake ? 'Refeita' : g.win ? 'Vitória' : 'Derrota'
  return (
    <li data-win={!g.remake && g.win}>
      <Art kind="tiles" id={g.champion.key ?? g.champion.name} />
      <span><strong>{outcome}</strong><small>{QUEUE[g.queue]}</small></span>
      <span>{g.champion.name}<small>{g.runes[0]?.name ?? 'Sem runas'}{g.secondary && ` e ${g.secondary.name}`}</small></span>
      <span>{g.kills}/{g.deaths}/{g.assists}<small>{g.queue === 'aram' ? 'ARAM' : `${one(g.cs * 60 / Math.max(1, g.seconds))} farm/min`}</small></span>
      <Items items={g.items} />
      <span><time>{moment.format(g.playedAt)}</time><small>{clock(g.seconds)}</small></span>
      <button className="quiet" aria-expanded={open} aria-label={`Detalhes da partida de ${g.champion.name}, ${moment.format(g.playedAt)}`} onClick={() => setOpen(!open)}>Detalhes</button>
      <Presence>{open && <Details who={who} game={g} />}</Presence>
    </li>
  )
}

const Items = ({ items }: { items: Api.Named[] }): ReactNode => (
  <ul className="items" aria-label="Itens finais">{items.map((i, n) => <li key={n} title={i.name}><Art kind="item" id={String(i.id)} /><span className="sr">{i.name}</span></li>)}</ul>
)

function Details({ who, game }: { who: Api.Who; game: Api.Game }) {
  const [data, setData] = useState<Api.Timeline | null>(null)
  const [fault, setFault] = useState<Api.Fault | null>(null)
  const load = () => { setFault(null); timeline(who, game.id).then(setData, e => setFault(faultOf(e))) }
  useEffect(load, [])
  const dots = (pick: 'gold' | 'cs') => data!.minutes.map(m => ({ key: String(m.minute), label: `${m.minute} min`, value: m[pick] }))
  return (
    <div className="details">
      <div className="rosters">
        {[true, false].map(ally => (
          <div key={String(ally)}>
            <h3>{ally ? 'Outros do time' : 'Adversários'}</h3>
            <ul>{game.others.filter(o => o.ally === ally).map((o, i) => <li key={i}><Art kind="tiles" id={o.champion.key ?? o.champion.name} /> {o.champion.name} <small>{o.kills}/{o.deaths}/{o.assists}</small></li>)}</ul>
          </div>
        ))}
      </div>
      {fault && <Trouble key={fault.message} fault={fault} retry={load} />}
      {!data && !fault && <p className="muted" role="status">Buscando a linha do tempo…</p>}
      {data && (
        <>
          <div className="split">
            <Chart title="Ouro acumulado" dots={dots('gold')} format={whole} valueName="Ouro" />
            <Chart title="Farm acumulado" dots={dots('cs')} format={whole} valueName="Farm" />
          </div>
          <h3>Ordem de compra</h3>
          {data.purchases.length ? <ol className="purchases">{data.purchases.map(p => <li key={p.minute}><small>{p.minute} min</small><span>{p.items.map(i => i.name).join(', ')}</span></li>)}</ol> : <p className="muted">Nenhuma compra registrada.</p>}
        </>
      )}
    </div>
  )
}
