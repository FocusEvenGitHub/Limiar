import { Suspense, lazy, useEffect, useRef, useState } from 'react'
import { Avatar } from './avatar'
import { turn } from './controls'
import { standing } from './format'
import { Icon } from './icons'
import { type Page, Rail } from './rail'
import { Entrance } from './screens/account'
import { Flow } from './screens/flow'
import { scene as sceneOf } from './scenes'
import { Social } from './social'
import { Stage } from './stage'
import { clearError, reportReady, saveSettings, useStore } from './store'

const SCREENS = {
  profile: lazy(() => import('./screens/profile')),
  collection: lazy(() => import('./screens/collection')),
  store: lazy(() => import('./screens/store')),
  clash: lazy(() => import('./screens/clash')),
  analytics: lazy(() => import('./analytics/page')),
  settings: lazy(() => import('./screens/settings')),
}
/** Fases que pedem a tela inteira. Lobby, fila e aceite acontecem na barra, sem interromper a navegação. */
const IMMERSIVE = ['championSelect', 'loading', 'postGame']

export function App() {
  const account = useStore(s => s.account)
  const name = useStore(s => s.view?.phase.name)
  const connection = useStore(s => s.view?.connection)
  const settings = useStore(s => s.settings)
  const error = useStore(s => s.error)
  const unsaved = useStore(s => s.view?.unsaved)
  const [page, setPage] = useState<Page>(null)
  const go = (next: Page) => { if (next !== page) turn(() => setPage(next)) }
  const [art, setArt] = useState(sceneOf().wide)
  const main = useRef<HTMLElement>(null)
  const opened = account !== undefined
  const loaded = Boolean(account)
  const scene = name && IMMERSIVE.includes(name) ? name : 'home'

  useEffect(() => { document.documentElement.dataset.motion = settings.motion }, [settings.motion])
  useEffect(() => { if (scene !== 'home') setPage(null) }, [scene])
  useEffect(() => setPage(null), [account?.id])
  useEffect(() => { if (opened) requestAnimationFrame(() => void reportReady()) }, [opened])
  useEffect(() => {
    main.current?.querySelector<HTMLElement>('h1')?.focus({ preventScroll: true })
  }, [scene, page, account?.id])
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== 'F11') return
      event.preventDefault()
      void saveSettings({ fullscreen: !settings.fullscreen })
    }
    addEventListener('keydown', onKey)
    return () => removeEventListener('keydown', onKey)
  }, [settings.fullscreen])

  const Screen = page && SCREENS[page]
  const found = name === 'readyCheck'
  // A Análise mostra perfis reais: o ranking da conta simulada não aparece ao lado deles.
  const simulated = loaded && page !== 'analytics'
  return (
    <div className="app" data-phase={name ?? 'home'} data-page={account === null ? 'account' : page ?? 'flow'}>
      <Stage scene={art} />
      <main ref={main} key={account === null ? 'account' : page ?? scene} inert={found}>
        {loaded && (page === 'profile' || page === 'analytics') && <ProfileTabs page={page} go={go} />}
        {!opened ? !error && <p className="muted">Abrindo…</p> : !loaded ? <Entrance /> : Screen ? <Suspense fallback={null}><Screen /></Suspense> : <Flow go={go} setArt={setArt} />}
      </main>
      {loaded && <Social key={`social-${scene}`} compact={!page && (scene === 'championSelect' || scene === 'loading')} />}
      {found && <div className="veil" aria-hidden />}
      {loaded && <Rail page={page} go={go} />}
      <p className="legal-short">Projeto não oficial, sem endosso da Riot Games.</p>
      <div className="corner">
        {simulated && (page || (scene !== 'championSelect' && scene !== 'loading')) && <ProfileChip current={page === 'profile'} onOpen={() => go('profile')} />}
      </div>
      <div className="status" role="status">
        {connection === 'reconnecting' && <p>Conexão perdida. Reconectando; as ações voltam em instantes.</p>}
        {unsaved && <p>O banco local não abriu. Contas, saldos e compras somem ao fechar o aplicativo.</p>}
        {connection === 'incompatible' && <p>Versão do cliente não suportada. As ações estão bloqueadas.</p>}
      </div>
      <div className="toast" role="alert">
        {error && <p>{error} <button onClick={clearError}>Fechar</button></p>}
      </div>
    </div>
  )
}

/** A conta simulada e a consulta de perfis de fora: vizinhas na navegação, nunca na mesma tela. */
function ProfileTabs({ page, go }: { page: 'profile' | 'analytics'; go: (page: Page) => void }) {
  return (
    <nav className="tabs" aria-label="Perfil">
      <button aria-current={page === 'profile' ? 'page' : undefined} onClick={() => go('profile')}><Icon name="user" />Minha conta</button>
      <button aria-current={page === 'analytics' ? 'page' : undefined} onClick={() => go('analytics')}><Icon name="chart" />Análise</button>
    </nav>
  )
}

function ProfileChip({ current, onOpen }: { current: boolean; onOpen: () => void }) {
  const profile = useStore(s => s.profile)
  const online = useStore(s => s.view?.connection === 'connected')
  return (
    <button className="chip" aria-label="Perfil" aria-current={current ? 'page' : undefined} onClick={onOpen}>
      {profile && (
        <>
          <span>
            <i data-online={online}>{online ? 'Online' : 'Sem conexão'}</i>
            <strong>{profile.name}</strong>
            <small>{profile.queues[0]?.queue} <b>{standing(profile.queues[0])}</b></small>
            <span className="level"><span style={{ '--part': profile.xpInLevel / (profile.xpInLevel + profile.xpToNext) } as React.CSSProperties} /><em>{profile.level}</em></span>
          </span>
          <Avatar name={profile.name} />
        </>
      )}
    </button>
  )
}
