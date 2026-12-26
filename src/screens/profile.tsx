import { useEffect, useState } from 'react'
import { Art } from '../art'
import { Choices, Presence } from '../controls'
import { HONOR, MODES, summary } from '../format'
import { Icon } from '../icons'
import { champion, loadProgress, skinName, useLoad, useStore } from '../store'
import { get } from '../transport'
import type { Entry, HonorKind } from '../types'
import { Scoreboard } from './flow'

const decimal = new Intl.NumberFormat('pt-BR', { maximumFractionDigits: 1 })
const number = new Intl.NumberFormat('pt-BR', { signDisplay: 'exceptZero' })

/** O treino não entra no histórico. */
const MODE_FILTER = [{ value: '', label: 'Todos' }, ...MODES.filter(m => m.mode !== 'practice').map(m => ({ value: m.name, label: m.name, icon: m.mode }))]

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
  const [mode, setMode] = useState('')
  const [open, setOpen] = useState<string | null>(null)
  // Honras chegam sem aviso: a página busca a contagem atual.
  useEffect(() => void loadProgress(), [])
  if (!profile || !wallet || !history) return null
  const shown = history.filter(m => !mode || m.mode === mode)
  const total = summary(shown)
  const date = new Intl.DateTimeFormat('pt-BR', { dateStyle: 'short', timeStyle: 'short' })
  return (
    <section className="page">
      <h1 tabIndex={-1}>{profile.name}</h1>
      <div className="xp">
        <strong>Nível {profile.level}</strong>
        <span className="level"><span style={{ '--part': profile.xpInLevel / (profile.xpInLevel + profile.xpToNext) } as React.CSSProperties} /></span>
        <span className="muted">Faltam {profile.xpToNext} pontos de experiência para o nível {profile.level + 1}</span>
      </div>
      <p className="muted">O ranking conta só partidas simuladas: +20 pontos por vitória, −15 por derrota. Não mede habilidade nem vem da Riot.</p>
      <div className="ranks">
        {profile.queues.map(q => (
          <div key={q.queue}><p>{q.queue}</p><strong>{q.tier ?? 'Sem classificação'}</strong>{q.tier && <p className="muted">{q.points} pontos, {q.wins} V e {q.losses} D</p>}</div>
        ))}
      </div>
      <h2>Honras recebidas</h2>
      <ul className="honors">
        {(Object.keys(HONOR) as HonorKind[]).map(kind => <li key={kind}><Icon name={HONOR[kind].icon} /><strong>{profile.honors[kind]}</strong>{HONOR[kind].label}</li>)}
      </ul>
      <h2>Partidas simuladas desta conta</h2>
      {history.length > 0 && (
        <Choices label="Modo" options={MODE_FILTER} value={mode} onChange={setMode} />
      )}
      {shown.length > 0 && (
        <div className="summary">
          <dl>
            {([
              ['Aproveitamento', `${Math.round((total.wins / total.games) * 100)}%`, `${total.wins} V e ${total.games - total.wins} D`],
              ['KDA', decimal.format(total.kda), 'abates e assistências por morte'],
              ['Dano por minuto', decimal.format(Math.round(total.damage)), 'médias da simulação'],
              ['Tropas por minuto', decimal.format(total.cs), 'médias da simulação'],
            ] as const).map(([label, value, detail]) => <div key={label}><dt>{label}</dt><dd><strong>{value}</strong><small>{detail}</small></dd></div>)}
          </dl>
          <table>
            <caption>Campeões mais usados</caption>
            <thead><tr><th>Campeão</th><th>Partidas</th><th>Vitórias</th><th>KDA</th></tr></thead>
            <tbody>{total.champions.map(c => <tr key={c.id}><th scope="row"><Art kind="tiles" id={c.id} skin={0} /><span>{champion(c.id)?.name}</span></th><td>{c.games}</td><td>{Math.round((c.wins / c.games) * 100)}%</td><td>{decimal.format(c.kda)}</td></tr>)}</tbody>
          </table>
        </div>
      )}
      {history.length > 0 && !shown.length && <p className="muted">Nenhuma partida neste modo.</p>}
      {!history.length && <p className="muted">Nenhuma ainda. Termine uma partida simulada e ela aparece aqui.</p>}
      <ul className="history">
        {shown.map(m => {
          const me = m.players.find(p => p.me)
          return me && (
            <li key={m.id} data-win={m.win}>
              <Art kind="tiles" id={me.champion} skin={me.skin} />
              <strong>{m.win ? 'Vitória' : 'Derrota'}</strong><span>{champion(me.champion)?.name}</span>
              <span>{me.kills}/{me.deaths}/{me.assists}</span><span>{m.mode}</span><time>{date.format(m.playedAt)}</time>
              <button className="quiet" aria-expanded={open === m.id} onClick={() => setOpen(open === m.id ? null : m.id)}>Placar</button>
              <Presence>{open === m.id && <div className="board"><Scoreboard result={m} /></div>}</Presence>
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
