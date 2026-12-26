import { Art } from '../art'
import { champion, skinName, useLoad, useStore } from '../store'
import { get } from '../transport'
import type { Entry } from '../types'

const number = new Intl.NumberFormat('pt-BR', { signDisplay: 'exceptZero' })

function reason({ reason, ref }: Entry) {
  if (reason === 'start') return 'Saldo inicial da conta'
  if (reason === 'match') return 'Partida simulada'
  if (reason === 'level') return `Nível ${ref} alcançado`
  const [id = '', skin] = ref.split(':')
  return `Compra: ${skinName(id, Number(skin))}`
}

export default function Profile() {
  const profile = useStore(s => s.profile)
  const wallet = useStore(s => s.wallet)
  const history = useLoad(() => get('history'))
  if (!profile || !wallet || !history) return null
  const date = new Intl.DateTimeFormat('pt-BR', { dateStyle: 'short', timeStyle: 'short' })
  return (
    <section className="page">
      <h1 tabIndex={-1}>{profile.name} <small>#{profile.tag}</small></h1>
      <div className="xp">
        <strong>Nível {profile.level}</strong>
        <span className="level"><span style={{ '--part': profile.xpInLevel / (profile.xpInLevel + profile.xpToNext) } as React.CSSProperties} /></span>
        <span className="muted">Faltam {profile.xpToNext} pontos de experiência para o nível {profile.level + 1}</span>
      </div>
      <p className="muted">Elo ainda fictício: as partidas não o alteram.</p>
      <div className="ranks">
        {profile.queues.map(q => (
          <div key={q.queue}><p>{q.queue}</p><strong>{q.tier}</strong><p className="muted">{q.points} pontos, {q.wins} vitórias e {q.losses} derrotas</p></div>
        ))}
      </div>
      <h2>Partidas simuladas desta conta</h2>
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
      <h2>Extrato</h2>
      <p className="muted">IP e RP são moedas fictícias, sem valor fora do Limiar. Não há venda nem recarga.</p>
      <table className="ledger">
        <thead><tr><th>Quando</th><th>Valor</th><th>Motivo</th></tr></thead>
        <tbody>
          {wallet.entries.map(e => (
            <tr key={`${e.kind}${e.reason}${e.ref}`}><td>{date.format(e.createdAt)}</td><td data-spent={e.amount < 0}>{number.format(e.amount)} {e.kind.toUpperCase()}</td><td>{reason(e)}</td></tr>
          ))}
        </tbody>
      </table>
    </section>
  )
}
