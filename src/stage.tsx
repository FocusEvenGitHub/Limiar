import { memo, useEffect, useState } from 'react'
import { Art } from './art'
import { VALLEY } from './scenes'
import { useStore } from './store'
import type { Phase } from './types'

/** Campeão que ocupa o fundo, como "id:visual", ou o endereço de uma cena. Texto simples para não redesenhar à toa. */
function subject(phase: Phase | undefined, home: string): string {
  switch (phase?.name) {
    case 'championSelect': {
      const me = phase.slots[phase.me]
      const id = me?.champion ?? me?.hover
      return id ? `${id}:${me?.champion ? me.skin : 0}` : home
    }
    case 'loading': return VALLEY
    case 'postGame': {
      const me = phase.players.find(p => p.me)
      return me ? `${me.champion}:${me.skin}` : home
    }
    default: return home
  }
}

const isScene = (art: string) => art.includes('.webp') || art.startsWith('data:')

/** Fundo permanente: a arte e as duas folhas que abrem e fecham conforme o estado (ver styles.css). */
export const Stage = memo(function Stage({ scene }: { scene: string }) {
  const current = useStore(s => subject(s.view?.phase, s.settings.backdrop || scene))
  // A arte anterior fica embaixo até a nova terminar de entrar.
  const [layers, setLayers] = useState([current])
  if (layers.at(-1) !== current) setLayers([layers.at(-1)!, current])
  useEffect(() => {
    const id = setTimeout(() => setLayers([current]), 2000)
    return () => clearTimeout(id)
  }, [current])
  return (
    <div className="stage" aria-hidden>
      {layers.map(art => {
        const [id, skin] = art.split(':')
        return isScene(art)
          ? <img key={art} className="scene" src={art} alt="" draggable={false} onLoad={e => { e.currentTarget.dataset.status = 'loaded' }} />
          : <Art key={art} kind="splash" id={id!} skin={Number(skin)} />
      })}
      <div className="shade" />
      <div className="leaf leaf-left" />
      <div className="leaf leaf-right" />
    </div>
  )
})
