import { useState } from 'react'
import { Art } from '../art'
import { Banner } from '../banner'
import { highlight } from '../format'
import { TeamChat } from '../social'
import { act, champion, parseSkin, saveSettings, skinName, useStore } from '../store'
import { TimeBar, Timer } from '../timer'
import type { Match, MatchResult } from '../types'
import { Select } from './select'

const number = new Intl.NumberFormat('pt-BR')

export function Flow() {
  const phase = useStore(s => s.view!.phase)
  switch (phase.name) {
    case 'championSelect': return <Select select={phase} />
    case 'loading': return <Loading match={phase} />
    case 'inGame': return <InGame match={phase} />
    case 'postGame': return <PostGame result={phase} />
    default: return <Home />
  }
}

/** A arte ocupa a tela. O jogo começa pela barra. */
function Home() {
  const { id, skin } = parseSkin(useStore(s => s.settings.backdrop))
  const subject = champion(id)
  const others = subject?.skins.filter(s => s.num !== skin).slice(0, 4) ?? []
  return (
    <section className="home">
      <ul aria-label="Trocar o fundo">
        {others.map(s => (
          <li key={s.num}>
            <button aria-label={`Usar ${s.name} como fundo`} title={s.name} onClick={() => void saveSettings({ backdrop: `${id}:${s.num}` })}>
              <Art kind="loading" id={id} skin={s.num} />
            </button>
          </li>
        ))}
      </ul>
      <h1 tabIndex={-1}>{skinName(id, skin)}</h1>
      <p>{subject?.name}, {subject?.title}</p>
    </section>
  )
}

function Loading({ match }: { match: Match }) {
  const team = (ally: boolean) => (
    <ul className="team" aria-label={ally ? 'Seu time' : 'Adversários'}>
      {match.players.filter(p => p.ally === ally).map(p => (
        <Banner key={p.name} champion={p.champion} skin={p.skin} side={ally ? 'ally' : 'foe'} title={skinName(p.champion, p.skin)} detail={p.name} me={p.me} />
      ))}
    </ul>
  )
  return (
    <section className="versus">
      {match.endsAt && <TimeBar from={match.startedAt} to={match.endsAt} />}
      <h1 tabIndex={-1} className="sr">Carregando partida</h1>
      <div className="side">{team(true)}<TeamChat id={match.chat} /></div>
      <p className="muted versus-mode">{match.mode}</p>
      <div className="side">{team(false)}</div>
    </section>
  )
}

function InGame({ match }: { match: Match }) {
  return (
    <section className="center">
      <h1 tabIndex={-1}>Partida em andamento</h1>
      <p className="big"><Timer since={match.startedAt} /></p>
      <p className="muted">O Limiar fica em repouso enquanto você joga. Esta partida é simulada.</p>
      <button className="secondary" onClick={() => void act({ type: 'endDemoMatch' })}>Encerrar partida simulada</button>
    </section>
  )
}

function PostGame({ result }: { result: MatchResult }) {
  const [board, setBoard] = useState(false)
  const team = result.players.filter(p => p.ally)
  const top = Math.max(...team.map(p => p.damage))
  return (
    <section className="post" data-win={result.win}>
      <header>
        <h1 tabIndex={-1}>{result.win ? 'Vitória' : 'Derrota'}</h1>
        <p className="muted">{result.mode}, {Math.round(result.durationSecs / 60)} minutos</p>
      </header>
      {board ? <Scoreboard result={result} /> : (
        <ul className="team" aria-label="Seu time">
          {team.map(p => (
            <Banner key={p.name} champion={p.champion} skin={p.skin} side="ally" me={p.me} title={skinName(p.champion, p.skin)} detail={p.name}>
              <span className="score">
                <strong>{p.kills}/{p.deaths}/{p.assists}</strong>
                <i style={{ '--part': p.damage / top } as React.CSSProperties} />
                <small>{number.format(p.damage)} de dano</small>
              </span>
              <em>{highlight(p, team)}</em>
            </Banner>
          ))}
        </ul>
      )}
      <div className="tabs">
        <button aria-pressed={!board} onClick={() => setBoard(false)}>Seu time</button>
        <button aria-pressed={board} onClick={() => setBoard(true)}>Placar completo</button>
      </div>
    </section>
  )
}

function Scoreboard({ result }: { result: MatchResult }) {
  return [true, false].map(ally => (
    <table key={String(ally)}>
      <caption>{ally ? 'Seu time' : 'Adversários'}</caption>
      <thead><tr><th>Campeão</th><th><abbr title="Abates, mortes e assistências">A/M/A</abbr></th><th>Dano</th><th>Ouro</th><th>Tropas</th></tr></thead>
      <tbody>
        {result.players.filter(p => p.ally === ally).map(p => (
          <tr key={p.name} data-me={p.me}>
            <th scope="row"><Art kind="tiles" id={p.champion} skin={p.skin} /><span>{champion(p.champion)?.name}<small>{p.name}</small></span></th>
            <td>{p.kills}/{p.deaths}/{p.assists}</td><td>{number.format(p.damage)}</td><td>{number.format(p.gold)}</td><td>{p.cs}</td>
          </tr>
        ))}
      </tbody>
    </table>
  ))
}
