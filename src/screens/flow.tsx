import { useEffect, useRef, useState } from 'react'
import { Art } from '../art'
import { Banner } from '../banner'
import { Presence, refocus } from '../controls'
import { HONOR, STATS, highlight, standing, standout } from '../format'
import { Icon, type IconName } from '../icons'
import { scene } from '../scenes'
import { TeamChat } from '../social'
import type { Page } from '../rail'
import { act, champion, skinName, useLoad, useStore } from '../store'
import { Percent, TimeBar } from '../timer'
import { get } from '../transport'
import type { HonorKind, Match, MatchResult } from '../types'
import { Select } from './select'

const number = new Intl.NumberFormat('pt-BR')

export function Flow({ go, setArt }: { go: (page: Page) => void; setArt: (art: string) => void }) {
  const phase = useStore(s => s.view!.phase)
  switch (phase.name) {
    case 'championSelect': return <Select select={phase} />
    case 'loading': return <Loading match={phase} />
    case 'postGame': return <PostGame result={phase} />
    default: return <Home go={go} setArt={setArt} />
  }
}

const COVER: Record<string, IconName> = { clash: 'clash', collection: 'bag' }

/** A arte ocupa a tela e o jogo começa pela barra. As novidades trocam só por clique, sem rotação automática. */
function Home({ go, setArt }: { go: (page: Page) => void; setArt: (art: string) => void }) {
  const news = useLoad(() => get('news'))
  const [index, setIndex] = useState(0)
  const item = news?.[index]
  const page = item?.page
  useEffect(() => setArt(scene(page).wide), [page])
  return (
    <section className="home">
      <h1 tabIndex={-1} className="sr">Início</h1>
      <div className="covers">
        <ul aria-label="Novidades">
          {news?.map((n, i) => (
            <li key={n.title}>
              <button aria-pressed={i === index} aria-label={n.title} onClick={() => setIndex(i)}>
                <span className="cover"><img src={scene(n.page).card} alt="" draggable={false} /></span>{n.kind}
              </button>
            </li>
          ))}
        </ul>
        {page && <button className="cover-link" onClick={() => go(page)}><Icon name={COVER[page] ?? 'home'} />Abrir {item.kind}</button>}
      </div>
      {item && (
        <article aria-live="polite" key={index}>
          <p className="kind">{item.kind}</p>
          <h2>{item.title}</h2>
          <p>{item.text}</p>
        </article>
      )}
      <p className="dots" aria-hidden>{news?.map((n, i) => <i key={n.title} data-on={i === index} />)}</p>
    </section>
  )
}

const HINTS = [
  'Os números do resultado são simulados: ninguém está jogando de verdade.',
  'O fundo da Home é seu: escolha qualquer visual na Coleção.',
  'A conversa da equipe termina junto com o carregamento.',
  'A Rito Gomes não existe. As notas de atualização dela, felizmente, também não.',
  'Reclamações sobre o balanceamento podem ser enviadas à Rito Gomes. Ninguém vai ler.',
]

function Loading({ match }: { match: Match }) {
  const team = (ally: boolean) => (
    <ul className="team" aria-label={ally ? 'Seu time' : 'Adversários'}>
      {match.players.filter(p => p.ally === ally).map((p, i) => (
        <Banner key={i} champion={p.champion} skin={p.skin} side={ally ? 'ally' : 'foe'} title={skinName(p.champion, p.skin)} detail={p.name} me={p.me} spells={p.spells} rune={p.runePage} emblem={champion(p.champion)?.tags[0]} />
      ))}
    </ul>
  )
  return (
    <section className="versus">
      <h1 tabIndex={-1} className="sr">Carregando partida</h1>
      <div className="progress">
        <TimeBar from={match.startedAt} to={match.endsAt} /><span><Percent from={match.startedAt} to={match.endsAt} /></span>
      </div>
      <p className="hint">{HINTS[match.startedAt % HINTS.length]}</p>
      <div className="side">{team(true)}<TeamChat id={match.chat} /></div>
      <p className="versus-mode"><strong>VS</strong>{match.mode}</p>
      <div className="side">{team(false)}</div>
    </section>
  )
}

const PRACTICE = 'Treino'

function Rewards({ result }: { result: MatchResult }) {
  const { reward: r, ranking } = result
  if (r?.xp === 0) return <p className="rewards" role="status"><em>{result.mode === PRACTICE ? 'O treino não é gravado e não rende recompensa.' : 'Partidas personalizadas não rendem recompensa.'}</em></p>
  if (!r) return <p className="notice" role="status">Esta partida não pôde ser gravada: não rendeu IP nem experiência.</p>
  return (
    <p className="rewards" role="status">
      <strong><Icon name="ip" />+{r.ip} IP</strong><strong><Icon name="rankedSolo" />+{r.xp} de experiência</strong>
      {ranking && <strong><Icon name="rankedFlex" />{ranking.change > 0 && '+'}{ranking.change} na ranqueada: {standing(ranking)}</strong>}
      {r.levelUp && <em><Icon name="mage" />Nível {r.levelUp} alcançado: +{r.rp} RP</em>}
    </p>
  )
}

/** Um reconhecimento por partida, a alguém do próprio time. Não rende nada. A faixa inteira abre as medalhas. */
function Honor({ name, open, toggle, give }: { name: string; open: boolean; toggle: () => void; give: (kind: HonorKind) => void }) {
  return (
    <>
      <button className="banner-hit" aria-label={`Honrar ${name}`} aria-expanded={open} onClick={toggle} />
      <Presence>{open && (
        <span className="medals" role="group" aria-label={`Honra para ${name}`}>
          {(Object.keys(HONOR) as HonorKind[]).map(kind => <button key={kind} aria-label={HONOR[kind].label} data-tip={HONOR[kind].label} onClick={() => give(kind)}><Icon name={HONOR[kind].icon} /></button>)}
        </span>
      )}</Presence>
    </>
  )
}

/** `fresh`: acabou de ser dada, e a medalha entra com o anel e os raios. */
function Seal({ kind, fresh }: { kind: HonorKind; fresh: boolean }) {
  return (
    <span className="seal" data-fresh={fresh} role="img" aria-label={`Honrado por ${HONOR[kind].label.toLowerCase()}`}>
      <svg viewBox="0 0 100 100" aria-hidden><path d="M50 4v14M50 82v14M4 50h14M82 50h14M17 17l10 10M73 73l10 10M83 17 73 27M27 73 17 83" /></svg>
      <Icon name={HONOR[kind].icon} />
    </span>
  )
}

const TABS = ['Seu time', 'Placar completo', 'Estatísticas'] as const

function PostGame({ result }: { result: MatchResult }) {
  const [tab, setTab] = useState<(typeof TABS)[number]>('Seu time')
  const team = result.players.filter(p => p.ally)
  const top = Math.max(...team.map(p => p.damage))
  const best = standout(result.players, true)
  const [choosing, setChoosing] = useState<number | null>(null)
  const [fresh, setFresh] = useState(false)
  const said = useRef<HTMLParagraphElement>(null)
  const { honor } = result
  // Partida não gravada não aceita honra, e o treino não tem colega.
  const canHonor = !honor && Boolean(result.reward) && team.length > 1
  const give = (player: number, kind: HonorKind) => { said.current?.focus(); setChoosing(null); setFresh(true); void act({ type: 'honor', honor: { player, kind } }) }
  return (
    <section className="post" data-win={result.win}>
      <header>
        <h1 tabIndex={-1}>{result.mode === PRACTICE ? 'Treino concluído' : result.win ? 'Vitória' : 'Derrota'}</h1>
        <p>{result.mode !== PRACTICE && <strong>{result.mode}</strong>}Duração simulada de {Math.round(result.durationSecs / 60)} minutos</p>
      </header>
      <Rewards result={result} />
      {(honor || canHonor) && (
        <p className="honor-line" role="status" ref={said} tabIndex={-1}>{honor ? `Você honrou ${result.players[honor.player]!.name} por ${HONOR[honor.kind].label.toLowerCase()}.` : tab === 'Seu time' && 'Clique na faixa de um colega para honrá-lo.'}</p>
      )}
      {tab === 'Estatísticas' ? <Stats result={result} /> : tab === 'Placar completo' ? <Scoreboard result={result} live /> : (
        <ul className="team" aria-label="Seu time" onKeyDown={e => { if (e.key === 'Escape' && choosing !== null) { refocus(e.currentTarget); setChoosing(null) } }}>
          {team.map((p, i) => {
            const at = result.players.indexOf(p)
            return <Banner key={i} champion={p.champion} skin={p.skin} side="ally" me={p.me} title={skinName(p.champion, p.skin)} detail={p.name} note={p === best ? standoutLabel(result, true) : highlight(p, team)}
              overlay={honor?.player === at ? <Seal kind={honor.kind} fresh={fresh} /> : canHonor && !p.me && <Honor name={p.name} open={choosing === at} toggle={() => setChoosing(choosing === at ? null : at)} give={kind => give(at, kind)} />}
            >
              <span className="score">
                <strong>{p.kills}/{p.deaths}/{p.assists}</strong>
                <i style={{ '--part': p.damage / top } as React.CSSProperties} />
                <small>{number.format(p.damage)} de dano</small>
              </span>
            </Banner>
          })}
        </ul>
      )}
      <div className="tabs">
        {TABS.map(t => <button key={t} aria-pressed={t === tab} onClick={() => setTab(t)}>{t}</button>)}
      </div>
    </section>
  )
}

const standoutLabel = (result: MatchResult, ally: boolean) => (ally === result.win ? 'MVP' : 'Melhor da derrota')

/** Uma medida por vez, na mesma escala para os dois times. */
function Stats({ result }: { result: MatchResult }) {
  const [index, setIndex] = useState(0)
  const [label, of, unit = ''] = STATS[index]!
  const rows = result.players.map(p => ({ p, value: of(p, result.players.filter(o => o.ally === p.ally)) }))
  const top = Math.max(1, ...rows.map(r => r.value))
  return (
    <div className="stats">
      <div className="pick" role="group" aria-label="Medida">
        {STATS.map(([name], i) => <button key={name} aria-pressed={i === index} onClick={() => setIndex(i)}>{name}</button>)}
      </div>
      {[true, false].map(ally => (
        <table key={String(ally)} data-side={ally ? 'ally' : 'foe'}>
          <caption>{ally ? 'Seu time' : 'Adversários'}</caption>
          <thead className="sr"><tr><th>Campeão</th><th>{label}</th></tr></thead>
          <tbody>
            {rows.filter(r => r.p.ally === ally).map(({ p, value }, i) => (
              <tr key={i} data-me={p.me}>
                <th scope="row"><Art kind="tiles" id={p.champion} skin={p.skin} /><span>{champion(p.champion)?.name}</span></th>
                <td><i style={{ '--part': value / top } as React.CSSProperties} />{number.format(value)}{unit}</td>
              </tr>
            ))}
          </tbody>
        </table>
      ))}
    </div>
  )
}

/** `live`: na tela de resultado, contas que ainda não são amigas podem ser adicionadas. */
export function Scoreboard({ result, live }: { result: MatchResult; live?: boolean }) {
  const friends = useStore(s => s.view!.friends)
  const stranger = (name: string) => !name.startsWith('Simulado ') && !friends.some(f => f.name === name)
  return [true, false].map(ally => (
    <table key={String(ally)}>
      <caption>{ally ? 'Seu time' : 'Adversários'}</caption>
      <thead><tr><th>Campeão</th><th><abbr title="Abates, mortes e assistências">A/M/A</abbr></th><th>Dano</th><th>Ouro</th><th>Tropas</th></tr></thead>
      <tbody>
        {result.players.filter(p => p.ally === ally).map((p, i) => (
          <tr key={i} data-me={p.me}>
            <th scope="row"><Art kind="tiles" id={p.champion} skin={p.skin} /><span>{champion(p.champion)?.name}<small>{p.name}{p === standout(result.players, ally) && <em> {standoutLabel(result, ally)}</em>}</small></span>{live && !p.me && stranger(p.name) && <button className="quiet" onClick={() => void act({ type: 'requestFriend', name: p.name })}>Pedir amizade</button>}</th>
            <td>{p.kills}/{p.deaths}/{p.assists}</td><td>{number.format(p.damage)}</td><td>{number.format(p.gold)}</td><td>{p.cs}</td>
          </tr>
        ))}
      </tbody>
    </table>
  ))
}
