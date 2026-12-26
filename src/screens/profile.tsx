import { Art } from '../art'
import { champion, useLoad } from '../store'
import { get } from '../transport'

export default function Profile() {
  const profile = useLoad(() => get('profile'))
  const history = useLoad(() => get('history'))
  if (!profile || !history) return null
  const date = new Intl.DateTimeFormat('pt-BR', { dateStyle: 'short', timeStyle: 'short' })
  return (
    <section className="page">
      <h1 tabIndex={-1}>{profile.name} <small>#{profile.tag}</small></h1>
      <p className="muted">Nível {profile.level}. Perfil e ranking fictícios.</p>
      <div className="ranks">
        {profile.queues.map(q => (
          <div key={q.queue}><p>{q.queue}</p><strong>{q.tier}</strong><p className="muted">{q.points} pontos, {q.wins} vitórias e {q.losses} derrotas</p></div>
        ))}
      </div>
      <h2>Partidas simuladas neste computador</h2>
      {!history.length && <p className="muted">Nenhuma ainda. Termine uma partida simulada e ela aparece aqui.</p>}
      <ul className="history">
        {history.map(m => {
          const me = m.players.find(p => p.me)
          return me && (
            <li key={m.id} data-win={m.win}>
              <Art kind="tiles" id={me.champion} skin={me.skin} />
              <strong>{m.win ? 'Vitória' : 'Derrota'}</strong><span>{champion(me.champion)?.name}</span>
              <span>{me.kills}/{me.deaths}/{me.assists}</span><span>{m.mode}</span><time>{date.format(m.playedAt)}</time>
            </li>
          )
        })}
      </ul>
    </section>
  )
}
