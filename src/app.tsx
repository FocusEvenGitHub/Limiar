import { Suspense, lazy, useEffect, useRef, useState } from 'react'
import { DemoPanel } from './demo'
import { Flow } from './screens/flow'
import { Social } from './social'
import { Stage } from './stage'
import { clearError, reportReady, saveSettings, useStore } from './store'
import type { Phase } from './types'

const PAGES = {
  profile: { label: 'Perfil', Screen: lazy(() => import('./screens/profile')) },
  collection: { label: 'Coleção', Screen: lazy(() => import('./screens/collection')) },
  clash: { label: 'Clash', Screen: lazy(() => import('./screens/clash')) },
  settings: { label: 'Ajustes', Screen: lazy(() => import('./screens/settings')) },
}
type Page = keyof typeof PAGES | null

const PLAY: Record<Phase['name'], string> = {
  home: 'Jogar',
  lobby: 'Lobby',
  matchmaking: 'Na fila',
  readyCheck: 'Partida encontrada',
  championSelect: 'Seleção',
  loading: 'Carregando',
  inGame: 'Em partida',
  postGame: 'Resultado',
}

export function App() {
  const name = useStore(s => s.view?.phase.name)
  const connection = useStore(s => s.view?.connection)
  const settings = useStore(s => s.settings)
  const error = useStore(s => s.error)
  const [page, setPage] = useState<Page>(null)
  const main = useRef<HTMLElement>(null)
  const loaded = name !== undefined

  useEffect(() => { document.documentElement.dataset.motion = settings.motion }, [settings.motion])
  // Mudança de estado do jogo sempre traz o jogador de volta ao fluxo.
  useEffect(() => { setPage(null) }, [name])
  useEffect(() => { if (loaded) requestAnimationFrame(() => void reportReady()) }, [loaded])
  useEffect(() => {
    main.current?.querySelector<HTMLElement>('h1')?.focus({ preventScroll: true })
  }, [name, page])
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== 'F11') return
      event.preventDefault()
      void saveSettings({ fullscreen: !settings.fullscreen })
    }
    addEventListener('keydown', onKey)
    return () => removeEventListener('keydown', onKey)
  }, [settings.fullscreen])

  const Screen = page && PAGES[page].Screen
  return (
    <div className="app" data-phase={name ?? 'home'} data-page={page ?? 'flow'}>
      <Stage />
      <nav aria-label="Principal">
        <p className="brand">Limiar</p>
        <button className="nav-play" aria-current={!page ? 'page' : undefined} onClick={() => setPage(null)}>{PLAY[name ?? 'home']}</button>
        {(Object.keys(PAGES) as (keyof typeof PAGES)[]).map(key => (
          <button key={key} aria-current={page === key ? 'page' : undefined} onClick={() => setPage(key)}>{PAGES[key].label}</button>
        ))}
        <p className="legal-short">Projeto não oficial, sem endosso da Riot Games.</p>
      </nav>
      <main ref={main} key={page ?? name}>
        {!loaded ? !error && <p className="muted">Abrindo…</p> : Screen ? <Suspense fallback={null}><Screen /></Suspense> : <Flow />}
      </main>
      {loaded && <Social />}
      <DemoPanel />
      <div className="status" role="status">
        {connection === 'reconnecting' && <p>Conexão perdida. Reconectando; as ações voltam em instantes.</p>}
        {connection === 'incompatible' && <p>Versão do cliente não suportada. As ações estão bloqueadas.</p>}
      </div>
      <div className="toast" role="alert">
        {error && <p>{error} <button onClick={clearError}>Fechar</button></p>}
      </div>
    </div>
  )
}
