import { useState } from 'react'
import { Art } from '../art'
import { act, champion, skinName, useLoad } from '../store'
import { get } from '../transport'
import type { Offer } from '../types'

const number = (value: number) => value.toLocaleString('pt-BR')
const label = (offer: Offer) => (offer.skin ? skinName(offer.champion, offer.skin) : champion(offer.champion)?.name ?? offer.champion)

/** Escolher um item só abre os detalhes; a compra fictícia exige um segundo clique. */
export default function Store() {
  const [version, setVersion] = useState(0)
  const store = useLoad(() => get('store'), version)
  const [skins, setSkins] = useState(false)
  const [open, setOpen] = useState<{ champion: string; skin: number } | null>(null)
  if (!store) return null
  const offer = open && store.offers.find(o => o.champion === open.champion && o.skin === open.skin)
  const buy = async (o: Offer, currency: 'essence' | 'rp') => {
    await act({ type: 'buyDemo', champion: o.champion, skin: o.skin, currency })
    setVersion(v => v + 1)
  }
  return (
    <section className="page">
      <h1 tabIndex={-1}>Loja</h1>
      <p className="notice">Demonstração: saldos e preços fictícios, nenhum dinheiro real. As compras somem ao fechar o app.</p>
      <div className="store-head">
        <p><strong data-testid="essence">{number(store.essence)}</strong> Essência Azul</p>
        <p><strong data-testid="rp">{number(store.rp)}</strong> RP</p>
      </div>
      {offer ? (
        <>
          <button className="quiet" onClick={() => setOpen(null)}>Voltar à loja</button>
          <div className="offer">
            <Art kind="loading" id={offer.champion} skin={offer.skin} />
            <div>
              <h2>{label(offer)}</h2>
              <p className="muted">{offer.skin ? `Visual de ${champion(offer.champion)?.name}` : champion(offer.champion)?.title}</p>
              {offer.owned ? <p role="status">Já está na sua coleção de demonstração.</p> : (
                <>
                  {offer.essence !== null && <button className="secondary" disabled={store.essence < offer.essence} onClick={() => void buy(offer, 'essence')}>Obter por {number(offer.essence)} de Essência Azul</button>}
                  <button className="secondary" disabled={store.rp < offer.rp} onClick={() => void buy(offer, 'rp')}>Obter por {number(offer.rp)} RP</button>
                  {store.rp < offer.rp && (offer.essence === null || store.essence < offer.essence) && <p className="muted">Saldo de demonstração insuficiente.</p>}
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
          <ul className="gallery">
            {store.offers.filter(o => !o.owned && (o.skin !== 0) === skins).map(o => (
              <li key={`${o.champion}:${o.skin}`}>
                <button onClick={() => setOpen(o)}>
                  <Art kind="loading" id={o.champion} skin={o.skin} />
                  <span>{label(o)}<small>{o.essence !== null && `${number(o.essence)} Essência ou `}{number(o.rp)} RP</small></span>
                </button>
              </li>
            ))}
          </ul>
        </>
      )}
    </section>
  )
}
