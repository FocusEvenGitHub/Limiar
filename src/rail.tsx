import { useEffect, useState } from 'react'
import { MODES, ROLE } from './format'
import { Icon, type IconName } from './icons'
import { act, useLoad, useStore } from './store'
import { TimeBar, Timer } from './timer'
import { get } from './transport'
import type { Lobby, Phase, Role } from './types'

export type Page = 'collection' | 'store' | 'clash' | 'profile' | 'settings' | null

/**
 * A barra lateral, que acompanha o jogador da Home ao resultado.
 * O botão principal fica sempre no mesmo lugar: jogar, procurar, aceitar, jogar de novo.
 */
export function Rail({ page, go }: { page: Page; go: (page: Page) => void }) {
  const phase = useStore(s => s.view!.phase)
  const [open, setOpen] = useState(phase.name === 'lobby')
  useEffect(() => setOpen(phase.name === 'lobby'), [phase.name])
  // Seleção e carregamento usam a barra para mostrar o time.
  if (!page && (phase.name === 'championSelect' || phase.name === 'loading')) {
    return <nav className="rail-mini" aria-label="Principal"><button className="quiet" onClick={() => go('settings')}>Ajustes</button></nav>
  }
  const item = (target: Page, icon: IconName, label: string) => (
    <button className="rail-item" aria-label={label} aria-current={page === target ? 'page' : undefined} onClick={() => go(target)}>
      <Icon name={icon} /><span className="tip" aria-hidden>{label}</span>
    </button>
  )
  return (
    <>
      <nav className="rail" aria-label="Principal">
        <div>
          {item(null, 'home', phase.name === 'postGame' ? 'Resultado' : phase.name === 'inGame' ? 'Partida' : 'Início')}
          {item('clash', 'clash', 'Clash')}
        </div>
        <Dock phase={phase} open={open} toggle={() => setOpen(!open)} back={page ? () => go(null) : null} />
        <div>
          <div>
            {item('collection', 'bag', 'Coleção')}
            {item('store', 'store', 'Loja')}
          </div>
          {item('settings', 'gear', 'Ajustes')}
        </div>
      </nav>
      {phase.name === 'home' && open && <Modes />}
      {phase.name === 'lobby' && open && <Party lobby={phase} />}
      {phase.name === 'readyCheck' && (
        <section className="flyout found" role="alertdialog" aria-label="Partida encontrada">
          <h2>Partida encontrada</h2>
          <p className="muted">{phase.modeLabel}</p>
          {phase.accepted ? <p>Você aceitou. Aguardando os outros jogadores.</p> : (
            <>
              <p className="big"><Timer until={phase.endsAt} /></p>
              <TimeBar from={phase.startedAt} to={phase.endsAt} />
              <button className="secondary" onClick={() => void act({ type: 'declineMatch' })}>Recusar</button>
            </>
          )}
        </section>
      )}
    </>
  )
}

function Dock({ phase, open, toggle, back }: { phase: Phase; open: boolean; toggle: () => void; back: (() => void) | null }) {
  const main = (label: string, onClick: () => void, props = {}) => <button className="dock-main" onClick={onClick} {...props}><span>{label}</span></button>
  switch (phase.name) {
    case 'home': return <div className="dock">{main('Jogar', toggle, { 'aria-expanded': open })}</div>
    case 'lobby': return (
      <div className="dock">
        <Pips lobby={phase} />
        {main('Procurar', () => void act({ type: 'startQueue' }), { 'aria-label': 'Procurar partida' })}
        <button className="quiet" aria-expanded={open} onClick={toggle}>{open ? 'Fechar grupo' : 'Ver grupo'}</button>
      </div>
    )
    case 'matchmaking': return (
      <div className="dock" data-searching>
        <p className="dock-main as-label" role="status" aria-label={`Procurando partida, ${phase.modeLabel}`}><span><Timer since={phase.startedAt} /></span></p>
        <small>Estimativa: {phase.estimateSecs}&nbsp;s</small>
        <button className="quiet" onClick={() => void act({ type: 'cancelQueue' })}>Cancelar busca</button>
      </div>
    )
    case 'readyCheck': return <div className="dock">{main(phase.accepted ? 'Aceito' : 'Aceitar', () => void act({ type: 'acceptMatch' }), { disabled: phase.accepted })}</div>
    case 'postGame': return (
      <div className="dock">
        {main('De novo', () => void act({ type: 'playAgain' }), { 'aria-label': 'Jogar de novo' })}
        <button className="quiet" onClick={() => void act({ type: 'returnHome' })}>Voltar ao início</button>
      </div>
    )
    default: return <div className="dock">{back && main('Voltar', back, { 'aria-label': 'Voltar à partida' })}</div>
  }
}

function Pips({ lobby }: { lobby: Lobby }) {
  return (
    <p className="pips" role="img" aria-label={`Grupo com ${lobby.members.length} de ${lobby.limit}`}>
      {Array.from({ length: lobby.limit }, (_, i) => <i key={i} data-filled={i < lobby.members.length}>{lobby.members[i]?.name[0]}</i>)}
    </p>
  )
}

function Modes() {
  const last = useLoad(() => get('history'))?.[0]?.mode
  return (
    <section className="flyout" aria-label="Modos de jogo">
      <h2>O que vamos jogar?</h2>
      <ul className="modes">
        {MODES.map(m => (
          <li key={m.mode}>
            <button onClick={() => void act({ type: 'createLobby', mode: m.mode })}>
              <strong>{m.name}</strong><span>{m.name === last ? 'Última partida' : m.detail}</span>
            </button>
          </li>
        ))}
      </ul>
    </section>
  )
}

function Party({ lobby }: { lobby: Lobby }) {
  const setRole = (index: 0 | 1, role: Role) => {
    const [first, second] = lobby.roles
    // Repetir uma função troca as duas de lugar.
    const other = index === 0 ? second : first
    const swapped = other === role ? lobby.roles[index] : other
    void act({ type: 'setRoles', roles: index === 0 ? [role, swapped] : [swapped, role] })
  }
  return (
    <section className="flyout" aria-label="Grupo">
      <h2>{lobby.modeLabel}</h2>
      {lobby.notice && <p className="notice">{lobby.notice}</p>}
      <ul className="party">
        {lobby.members.map(m => (
          <li key={m.id}>
            <span>{m.name}</span>
            {m.me ? <small>Você</small> : <button className="quiet" onClick={() => void act({ type: 'kick', member: m.id })} aria-label={`Remover ${m.name}`}>Remover</button>}
          </li>
        ))}
      </ul>
      {lobby.members.length < lobby.limit && <p className="muted">Cabem mais {lobby.limit - lobby.members.length}. Convide pela lista de amigos.</p>}
      {lobby.mode !== 'aram' && (
        <div className="roles">
          {(['Primeira função', 'Segunda função'] as const).map((label, i) => (
            <label key={label}>{label}
              <select value={lobby.roles[i]} onChange={e => setRole(i as 0 | 1, e.target.value as Role)}>
                {(Object.keys(ROLE) as Role[]).map(r => <option key={r} value={r}>{ROLE[r]}</option>)}
              </select>
            </label>
          ))}
        </div>
      )}
      <button className="quiet" onClick={() => void act({ type: 'leaveLobby' })}>Sair do grupo</button>
    </section>
  )
}
