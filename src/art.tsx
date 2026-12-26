import { memo, useState } from 'react'
import { inTauri } from './transport'

type Kind = 'splash' | 'loading' | 'tiles' | 'spell' | 'item'

function url(kind: Kind, id: string) {
  if (inTauri) return navigator.userAgent.includes('Windows') ? `http://art.localhost/${kind}/${id}` : `art://localhost/${kind}/${id}`
  const versioned = kind === 'spell' || kind === 'item'
  return `https://ddragon.leagueoflegends.com/cdn/${versioned ? `16.24.1/img/${kind}` : `img/champion/${kind}`}/${id}.${versioned ? 'png' : 'jpg'}`
}

/** O Data Dragon usa outra grafia só nas imagens deste campeão. */
const fileName = (id: string) => (id === 'Fiddlesticks' ? 'FiddleSticks' : id)

/** Sem rede ou sem imagem, mostra faixas abstratas próprias, com cor derivada do nome. */
export const Art = memo(function Art({ kind, id, skin = 0, className = '' }: { kind: Kind; id: string; skin?: number; className?: string }) {
  const file = kind === 'spell' || kind === 'item' ? id : `${fileName(id)}_${skin}`
  const [state, setState] = useState<{ file: string; status: 'loaded' | 'failed' } | null>(null)
  const status = state?.file === file ? state.status : 'pending'
  const hue = [...id].reduce((sum, c) => (sum * 31 + c.charCodeAt(0)) % 90, 7) + 290
  return (
    <span className={`art ${className}`} data-status={status} data-id={file} style={{ '--hue': hue } as React.CSSProperties} aria-hidden>
      {status !== 'failed' && (
        <img
          key={file}
          src={url(kind, file)}
          alt=""
          loading={kind === 'splash' ? 'eager' : 'lazy'}
          decoding="async"
          draggable={false}
          onLoad={() => setState({ file, status: 'loaded' })}
          onError={() => setState({ file, status: 'failed' })}
        />
      )}
    </span>
  )
})
