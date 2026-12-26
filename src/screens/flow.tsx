import { Art } from '../art'
import { MODES, PRESENCE, ROLE, highlights } from '../format'
import { act, champion, useStore } from '../store'
import { TimeBar, Timer } from '../timer'
import type { Lobby, Match, MatchResult, Player, Queue, ReadyCheck, Role } from '../types'
import { Select } from './select'

export function Flow() {
  const phase = useStore(s => s.view!.phase)
  switch (phase.name) {
    case 'home': return <Home />
    case 'lobby': return <LobbyScreen lobby={phase} />
    case 'matchmaking': return <QueueScreen queue={phase} />
    case 'readyCheck': return <Ready check={phase} />
    case 'championSelect': return <Select select={phase} />
    case 'loading': return <Loading match={phase} />
    case 'inGame': return <InGame match={phase} />
    case 'postGame': return <PostGame result={phase} />
  }
}

function Home() {
  return (
    <section className="home">
      <h1 tabIndex={-1}>O que vamos jogar?</h1>
      <ul className="modes">
        {MODES.map(m => (
          <li key={m.mode}>
            <button onClick={() => void act({ type: 'createLobby', mode: m.mode })}>
              <strong>{m.name}</strong><span>{m.detail}</span>
            </button>
          </li>
        ))}
      </ul>
    </section>
  )
}

function LobbyScreen({ lobby }: { lobby: Lobby }) {
  const setRole = (index: 0 | 1, role: Role) => {
    const [first, second] = lobby.roles
    // Repetir uma função troca as duas de lugar.
    const other = index === 0 ? second : first
    const swapped = other === role ? lobby.roles[index] : other
    void act({ type: 'setRoles', roles: index === 0 ? [role, swapped] : [swapped, role] })
  }
  return (
    <section className="lobby">
      <h1 tabIndex={-1}>{lobby.modeLabel}</h1>
      {lobby.notice && <p className="notice">{lobby.notice}</p>}
      <ul className="party">
        {Array.from({ length: lobby.limit }, (_, i) => {
          const m = lobby.members[i]
          return (
            <li key={m?.id ?? i} data-empty={!m}>
              <span>{m?.name ?? 'Vaga livre'}</span>
              {m?.me && <small>Você</small>}
              {m && !m.me && <button className="quiet" onClick={() => void act({ type: 'kick', member: m.id })} aria-label={`Remover ${m.name}`}>Remover</button>}
            </li>
          )
        })}
      </ul>
      <p className="muted">Convide pela lista de amigos. Só quem está {PRESENCE.online.toLowerCase()} pode entrar.</p>
      {lobby.mode !== 'aram' && (
        <div className="roles">
          {(['Primeira função', 'Segunda função'] as const).map((label, i) => (
            <label key={label}>{label}
              <select value={lobby.roles[i]} onChange={e => setRole(i as 0 | 1, e.target.value as Role)}>
                {(Object.keys(ROLE) as Role[]).map(r => <option key={r} value={r}>{ROLE[r]}</option>)}
              </select>
            </label>
          ))}
        </div>
      )}
      <div className="actions">
        <button className="primary" onClick={() => void act({ type: 'startQueue' })}>Procurar partida</button>
        <button className="quiet" onClick={() => void act({ type: 'leaveLobby' })}>Sair do lobby</button>
      </div>
    </section>
  )
}

function QueueScreen({ queue }: { queue: Queue }) {
  return (
    <section className="center">
      <h1 tabIndex={-1}>Procurando partida</h1>
      <p className="muted">{queue.modeLabel}</p>
      <p className="big"><Timer since={queue.startedAt} /></p>
      <p className="muted">Estimativa: {queue.estimateSecs} segundos</p>
      <button className="secondary" onClick={() => void act({ type: 'cancelQueue' })}>Cancelar busca</button>
    </section>
  )
}

function Ready({ check }: { check: ReadyCheck }) {
  return (
    <section className="center">
      <h1 tabIndex={-1}>Partida encontrada</h1>
      <p className="muted">{check.modeLabel}</p>
      {check.accepted ? <p className="big small">Aceita. Aguardando os outros jogadores.</p> : (
        <>
          <p className="big"><Timer until={check.endsAt} /></p>
          <TimeBar from={check.startedAt} to={check.endsAt} />
          <button className="primary huge" onClick={() => void act({ type: 'acceptMatch' })}>Aceitar</button>
          <button className="secondary" onClick={() => void act({ type: 'declineMatch' })}>Recusar</button>
        </>
      )}
    </section>
  )
}

function Loading({ match }: { match: Match }) {
  const team = (ally: boolean) => (
    <ul className="cards" aria-label={ally ? 'Seu time' : 'Time adversário'}>
      {match.players.filter(p => p.ally === ally).map(p => <Card key={p.name} player={p} />)}
    </ul>
  )
  return (
    <section className="loading">
      <h1 tabIndex={-1} className="sr">Carregando partida</h1>
      {team(true)}
      {match.endsAt && <TimeBar from={match.startedAt} to={match.endsAt} />}
      {team(false)}
    </section>
  )
}

function Card({ player: p }: { player: Player }) {
  return (
    <li data-me={p.me}>
      <Art kind="loading" id={p.champion} skin={p.skin} />
      <strong>{champion(p.champion)?.name}</strong><span>{p.name}</span>
    </li>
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
  const awards = highlights(result.players)
  const number = new Intl.NumberFormat('pt-BR')
  return (
    <section className="post" data-win={result.win}>
      <h1 tabIndex={-1}>{result.win ? 'Vitória' : 'Derrota'}</h1>
      <p className="muted">{result.mode}, {Math.round(result.durationSecs / 60)} minutos</p>
      <div className="actions">
        <button className="primary" onClick={() => void act({ type: 'playAgain' })}>Jogar de novo</button>
        <button className="quiet" onClick={() => void act({ type: 'returnHome' })}>Voltar ao início</button>
      </div>
      {[true, false].map(ally => (
        <table key={String(ally)}>
          <caption>{ally ? 'Seu time' : 'Adversários'}</caption>
          <thead><tr><th>Campeão</th><th><abbr title="Abates, mortes e assistências">A/M/A</abbr></th><th>Dano</th><th>Ouro</th><th>Tropas</th></tr></thead>
          <tbody>
            {result.players.filter(p => p.ally === ally).map(p => (
              <tr key={p.name} data-me={p.me}>
                <th scope="row">
                  <Art kind="tiles" id={p.champion} skin={p.skin} />
                  <span>{champion(p.champion)?.name}<small>{p.name}{awards.has(p) && <em> {awards.get(p)}</em>}</small></span>
                </th>
                <td>{p.kills}/{p.deaths}/{p.assists}</td><td>{number.format(p.damage)}</td><td>{number.format(p.gold)}</td><td>{p.cs}</td>
              </tr>
            ))}
          </tbody>
        </table>
      ))}
    </section>
  )
}
