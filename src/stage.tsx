import { memo } from 'react'
import { Art } from './art'
import { useStore } from './store'
import type { Phase } from './types'

const HOME = 'Kindred:0'

/** Campeão que ocupa o fundo, como "id:visual". Texto simples para não redesenhar à toa. */
function subject(phase: Phase | undefined): string | null {
  switch (phase?.name) {
    case 'inGame': return null
    case 'championSelect': {
      const me = phase.slots[phase.me]
      const id = me?.champion ?? phase.hover
      return id ? `${id}:${me?.champion ? me.skin : 0}` : HOME
    }
    case 'loading':
    case 'postGame': {
      const me = (phase.players as { me: boolean; champion: string; skin: number }[]).find(p => p.me)
      return me ? `${me.champion}:${me.skin}` : HOME
    }
    default: return HOME
  }
}

/** Fundo permanente: a arte e as duas folhas que abrem e fecham conforme o estado (ver styles.css). */
export const Stage = memo(function Stage() {
  const current = useStore(s => subject(s.view?.phase))
  const [id, skin] = current?.split(':') ?? []
  return (
    <div className="stage" aria-hidden>
      {id && <Art kind="splash" id={id} skin={Number(skin)} />}
      <div className="leaf leaf-left" />
      <div className="leaf leaf-right" />
    </div>
  )
})
