import { useLoad } from '../store'
import { get } from '../transport'

export default function Clash() {
  const cups = useLoad(() => get('clash'))
  const date = new Intl.DateTimeFormat('pt-BR', { dateStyle: 'full' })
  return (
    <section className="page">
      <h1 tabIndex={-1}>Clash</h1>
      <p className="notice">Só consulta, com datas fictícias. Para se inscrever ou montar equipe, use o cliente oficial.</p>
      <ul className="cups">
        {cups?.map(c => <li key={c.startsAt}><strong>{c.name}</strong><span>{c.day}</span><time>{date.format(c.startsAt)}</time></li>)}
      </ul>
    </section>
  )
}
