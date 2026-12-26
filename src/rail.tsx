import { type ReactNode, useEffect, useState } from 'react'
import { Avatar } from './avatar'
import { MODES, ROLE, clock } from './format'
import { Icon, type IconName } from './icons'
import { act, useLoad, useStore } from './store'
import { TimeBar, Timer } from './timer'
import { get } from './transport'
import type { Lobby, Mode, Phase, Role } from './types'

export type Page = 'collection' | 'store' | 'clash' | 'analytics' | 'profile' | 'settings' | null

/**
 * A barra lateral, que acompanha o jogador da Home ao resultado.
 * O botão principal fica sempre no mesmo lugar: jogar, procurar, aceitar, jogar de novo.
 */
export function Rail({ page, go }: { page: Page; go: (page: Page) => void }) {
  const phase = useStore(s => s.view!.phase)
  const invites = useStore(s => s.view!.invites)
  const [open, setOpen] = useState(phase.name === 'lobby')
  useEffect(() => setOpen(phase.name === 'lobby'), [phase.name])
  // Ao abrir uma página, o painel do grupo sai da frente dela; volta na Home.
  useEffect(() => setOpen(phase.name === 'lobby' && !page), [page])
  // Seleção e carregamento usam a barra para mostrar o time.
  if (!page && (phase.name === 'championSelect' || phase.name === 'loading')) {
    return <nav className="rail-mini" aria-label="Principal"><button aria-label="Ajustes" title="Ajustes" onClick={() => go('settings')}><Icon name="gear" /></button></nav>
  }
  const item = (target: Page, icon: IconName, label: string) => (
    <button className="rail-item" aria-label={label} aria-current={page === target ? 'page' : undefined} onClick={() => go(target)}>
      <Icon name={icon} /><span className="tip" aria-hidden>{label}</span>
    </button>
  )
  return (
    <>
      <nav className="rail" aria-label="Principal">
        <div className="rail-top">
          {item(null, 'home', phase.name === 'postGame' ? 'Resultado' : 'Início')}
          {item('clash', 'clash', 'Clash')}
          {item('analytics', 'chart', 'Análise')}
        </div>
        <Dock phase={phase} open={open} toggle={() => setOpen(!open)} back={page ? () => go(null) : null} />
        <div className="rail-bottom">
          {item('collection', 'bag', 'Coleção')}
          {item('store', 'store', 'Loja')}
          <Wallet />
          {item('settings', 'gear', 'Ajustes')}
        </div>
      </nav>
      {phase.name === 'home' && open && <Modes />}
      {phase.name === 'lobby' && open && <Party lobby={phase} />}
      {phase.name === 'matchmaking' && phase.notice && !page && <p className="notice requeue" role="status">{phase.notice}</p>}
      {invites.length > 0 && (
        <ul className="invites" aria-label="Convites" aria-live="polite">
          {invites.map(i => (
            <li key={i.party}>
              <Avatar name={i.from} />
              <span><strong>{i.from}</strong> convidou você<small>{i.modeLabel} · <Timer until={i.endsAt} /></small></span>
              <button className="primary" aria-label={`Entrar no grupo de ${i.from}`} onClick={() => void act({ type: 'answerInvite', party: i.party, accept: true })}>Entrar</button>
              <button className="quiet" aria-label={`Recusar convite de ${i.from}`} onClick={() => void act({ type: 'answerInvite', party: i.party, accept: false })}>Recusar</button>
            </li>
          ))}
        </ul>
      )}
      {phase.name === 'readyCheck' && (
        <section className="found" role="alertdialog" aria-label="Partida encontrada">
          <div><h2>Partida encontrada</h2><p>{phase.modeLabel}, {phase.ready} de 10 aceitaram</p></div>
          {phase.accepted ? <p>Você aceitou. Aguardando os outros jogadores.</p> : (
            <>
              <p className="big"><Timer until={phase.endsAt} /></p>
              <button className="secondary" onClick={() => void act({ type: 'declineMatch' })}>Recusar</button>
              <TimeBar from={phase.startedAt} to={phase.endsAt} />
            </>
          )}
        </section>
      )}
    </>
  )
}

const number = new Intl.NumberFormat('pt-BR')

function Wallet() {
  const wallet = useStore(s => s.wallet)
  return (
    <div className="wallet">
      <p title="IP fictício"><Icon name="ip" />{wallet && number.format(wallet.ip)}<span className="sr"> IP, saldo fictício</span></p>
      <p title="RP fictício"><Icon name="rp" />{wallet && number.format(wallet.rp)}<span className="sr"> RP, saldo fictício</span></p>
    </div>
  )
}

/** Losango entre duas hastes. No grupo, a de cima mostra as vagas e a de baixo, as funções ou a fila. */
function Dock({ phase, open, toggle, back }: { phase: Phase; open: boolean; toggle: () => void; back: (() => void) | null }) {
  const main = (label: string, onClick: () => void, props = {}) => <button className="dock-main" onClick={onClick} {...props}><span>{label}</span></button>
  const dock = (middle: ReactNode, above?: ReactNode, below?: ReactNode) => (
    <div className="dock" data-searching={phase.name === 'matchmaking'}>
      <div className="stem">{above}</div>
      {middle}
      <div className="stem">{below}</div>
      {middle && <svg className="chevrons" viewBox="0 0 20 60" aria-hidden><path d="M2 14 12 30 2 46M8 8l11 22L8 52" /></svg>}
    </div>
  )
  switch (phase.name) {
    case 'home': return dock(main('Jogar', toggle, { 'aria-expanded': open }))
    case 'lobby': return dock(
      leads(phase)
        ? main('Procurar', () => void act({ type: 'startQueue' }), { 'aria-label': 'Procurar partida' })
        : main('Aguarde', () => undefined, { disabled: true, 'aria-label': 'Só quem lidera o grupo procura partida', title: 'Só quem lidera o grupo procura partida' }),
      <Pips {...phase} />,
      <>
        {phase.mode !== 'aram' && <p className="stem-roles" role="img" aria-label={`Funções: ${mine(phase).roles.map(r => ROLE[r]).join(' e ')}`}>{mine(phase).roles.map(r => <Icon key={r} name={r} />)}</p>}
        <button aria-expanded={open} aria-label={open ? 'Fechar grupo' : 'Ver grupo'} onClick={toggle}>Grupo</button>
      </>,
    )
    case 'matchmaking': return dock(
      <p className="dock-main as-label" role="status" aria-label={`Procurando partida, ${phase.modeLabel}`}><span>Na fila</span></p>,
      <Pips {...phase} />,
      <>
        <strong><Timer since={phase.startedAt} /></strong>
        <small>de ~{clock(phase.estimateSecs)}</small>
        {leads(phase)
          ? <button aria-label="Cancelar busca" onClick={() => void act({ type: 'cancelQueue' })}>Cancelar</button>
          : <button aria-label="Sair do grupo" onClick={() => void act({ type: 'leaveLobby' })}>Sair</button>}
      </>,
    )
    case 'readyCheck': return dock(main(phase.accepted ? 'Aceito' : 'Aceitar', () => void act({ type: 'acceptMatch' }), { disabled: phase.accepted }))
    case 'postGame': return dock(
      main('Jogar de\u00a0novo', () => void act({ type: 'playAgain' })),
      null,
      <button aria-label="Voltar ao início" onClick={() => void act({ type: 'returnHome' })}>Sair</button>,
    )
    default: return dock(back && main('Voltar', back, { 'aria-label': 'Voltar à partida' }))
  }
}

const mine = ({ members }: Pick<Lobby, 'members'>) => members.find(m => m.me)!
const leads = (group: Pick<Lobby, 'members'>) => mine(group).leader

function Pips({ members, limit }: Pick<Lobby, 'members' | 'limit'>) {
  return (
    <p className="pips" role="img" aria-label={`Grupo com ${members.length} de ${limit}`}>
      {Array.from({ length: limit }, (_, i) => <i key={i}>{members[i] && <Avatar name={members[i].name} />}</i>)}
    </p>
  )
}

function Modes() {
  const played = useLoad(() => get('history'))?.[0]?.mode
  const last = MODES.find(m => m.name === played)
  const create = (mode: Mode) => void act({ type: 'createLobby', mode })
  return (
    <section className="flyout" aria-label="Modos de jogo">
      <h2>O que vamos jogar?</h2>
      <ul className="modes">
        {MODES.map(m => (
          <li key={m.mode}>
            <button onClick={() => create(m.mode)}>
              <strong>{m.name}</strong><span>{m.detail}</span>
            </button>
          </li>
        ))}
      </ul>
      {last && <button className="last-mode" onClick={() => create(last.mode)}><small>Última partida</small>{last.name}</button>}
    </section>
  )
}

function Party({ lobby }: { lobby: Lobby }) {
  const [roles, leader] = [mine(lobby).roles, leads(lobby)]
  const setRole = (index: 0 | 1, role: Role) => {
    const [first, second] = roles
    // Repetir uma função troca as duas de lugar.
    const other = index === 0 ? second : first
    const swapped = other === role ? roles[index] : other
    void act({ type: 'setRoles', roles: index === 0 ? [role, swapped] : [swapped, role] })
  }
  return (
    <section className="flyout" aria-label="Grupo">
      <h2>{lobby.modeLabel}</h2>
      {lobby.notice && <p className="notice">{lobby.notice}</p>}
      <ul className="party">
        {lobby.members.map(m => (
          <li key={m.id}>
            <Avatar name={m.name} /><span>{m.name}{m.leader && <small> Líder</small>}</span>
            {lobby.mode !== 'aram' && <span className="party-roles" role="img" aria-label={m.roles.map(r => ROLE[r]).join(' e ')}>{m.roles.map(r => <Icon key={r} name={r} />)}</span>}
            {m.me ? <small>Você</small> : leader && <button className="quiet" onClick={() => void act({ type: 'kick', member: m.id })} aria-label={`Remover ${m.name}`}>Remover</button>}
          </li>
        ))}
      </ul>
      {lobby.members.length < lobby.limit && <p className="muted">Cabem mais {lobby.limit - lobby.members.length}. {leader ? 'Convide pela lista de amigos. ' : ''}Lugares vazios ficam com jogadores simulados.</p>}
      {lobby.mode !== 'aram' && (
        <div className="roles">
          {(['Primeira função', 'Segunda função'] as const).map((label, i) => (
            <label key={label}>{label}
              <select value={roles[i]} onChange={e => setRole(i as 0 | 1, e.target.value as Role)}>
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
