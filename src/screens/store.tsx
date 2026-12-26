import { useState } from 'react'
import { Art } from '../art'
import { matches } from '../format'
import { Icon } from '../icons'
import { act, champion, loadProgress, skinName, useLoad, useStore } from '../store'
import { get } from '../transport'
import type { Currency, Offer } from '../types'

const number = (value: number) => value.toLocaleString('pt-BR')
const label = (offer: Offer) => (offer.skin ? skinName(offer.champion, offer.skin) : champion(offer.champion)?.name ?? offer.champion)

/** Escolher um item só abre os detalhes; a compra exige um segundo clique. */
export default function Store() {
  const [version, setVersion] = useState(0)
  const offers = useLoad(() => get('store'), version)
  const wallet = useStore(s => s.wallet)
  const [skins, setSkins] = useState(false)
  const [query, setQuery] = useState('')
  const [open, setOpen] = useState<Offer | null>(null)
  // Compra feita agora, e não um item que já era da conta.
  const [fresh, setFresh] = useState(false)
  const show = (offer: Offer | null) => { setFresh(false); setOpen(offer) }
  if (!offers || !wallet) return null
  const buy = async (o: Offer, currency: Currency) => {
    await act({ type: 'buy', champion: o.champion, skin: o.skin, currency })
    await loadProgress()
    setVersion(v => v + 1)
    setFresh(true)
  }
  const bought = open && !offers.some(o => o.champion === open.champion && o.skin === open.skin)
  const list = offers.filter(o => (o.skin !== 0) === skins && (matches(label(o), query) || matches(champion(o.champion)?.name ?? '', query)))
  return (
    <section className="page">
      <h1 tabIndex={-1}>Loja</h1>
      <p className="notice">Moedas fictícias, nenhum dinheiro real. Você ganha IP ao jogar e RP ao subir de nível.</p>
      <div className="store-head">
        <p><Icon name="ip" /><strong data-testid="ip">{number(wallet.ip)}</strong> IP</p>
        <p><Icon name="rp" /><strong data-testid="rp">{number(wallet.rp)}</strong> RP</p>
      </div>
      {open ? (
        <>
          <button className="quiet" onClick={() => show(null)}>Voltar à loja</button>
          <div className="offer">
            <div className="card"><Art kind="loading" id={open.champion} skin={open.skin} />{bought && <span className="stamp" data-fresh={fresh} aria-hidden><Icon name="bag" /></span>}</div>
            <div>
              <h2>{label(open)}</h2>
              <p className="muted">{open.skin ? `Visual de ${champion(open.champion)?.name}` : champion(open.champion)?.title}</p>
              {bought ? <p role="status">Já está na sua mochila.</p> : (
                <>
                  {open.ip !== null && <button className="secondary" disabled={wallet.ip < open.ip} onClick={() => void buy(open, 'ip')}><Icon name="ip" />Comprar por {number(open.ip)} IP</button>}
                  <button className="secondary" disabled={wallet.rp < open.rp} onClick={() => void buy(open, 'rp')}><Icon name="rp" />Comprar por {number(open.rp)} RP</button>
                  {wallet.rp < open.rp && (open.ip === null || wallet.ip < open.ip) && <p className="muted">Saldo insuficiente. Jogue partidas para ganhar IP e subir de nível.</p>}
                </>
              )}
            </div>
          </div>
        </>
      ) : (
        <>
          <div className="tabs">
            <button aria-pressed={!skins} onClick={() => setSkins(false)}>Campeões</button>
            <button aria-pressed={skins} onClick={() => setSkins(true)}>Visuais</button>
          </div>
          <input type="search" value={query} onChange={e => setQuery(e.target.value)} placeholder="Buscar na loja" aria-label="Buscar na loja" />
          {skins && <p className="muted">Só aparecem visuais dos campeões que você tem.</p>}
          {!list.length && <p className="muted">Nada à venda com esse nome.</p>}
          <ul className="gallery">
            {list.map(o => (
              <li key={`${o.champion}:${o.skin}`}>
                <button onClick={() => show(o)}>
                  <Art kind="loading" id={o.champion} skin={o.skin} />
                  <span>{label(o)}<small>{o.ip !== null && `${number(o.ip)} IP ou `}{number(o.rp)} RP</small></span>
                </button>
              </li>
            ))}
          </ul>
        </>
      )}
    </section>
  )
}
