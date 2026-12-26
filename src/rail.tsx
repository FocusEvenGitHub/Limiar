import { type ReactNode, useEffect, useState } from 'react'
import { Avatar } from './avatar'
import { Choices, Presence } from './controls'
import { LEVEL, LEVELS, MODES, ROLE, ROLES, clock } from './format'
import { Icon, type IconName } from './icons'
import { act, useLoad, useStore } from './store'
import { TimeBar, Timer } from './timer'
import { get } from './transport'
import type { Level, Lobby, Mode, Phase, Role } from './types'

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
        </div>
        <Dock phase={phase} open={open} toggle={() => setOpen(!open)} back={page ? () => go(null) : null} />
        <div className="rail-bottom">
          {item('collection', 'bag', 'Coleção')}
          {item('store', 'store', 'Loja')}
          <Wallet />
          {item('settings', 'gear', 'Ajustes')}
        </div>
      </nav>
      <Presence>{phase.name === 'home' && open && <Modes />}</Presence>
      <Presence>{phase.name === 'lobby' && open && <Party lobby={phase} />}</Presence>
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
      <p title="IP fictício"><Icon name="ip" />{wallet && <b key={wallet.ip}>{number.format(wallet.ip)}</b>}<span className="sr"> IP, saldo fictício</span></p>
      <p title="RP fictício"><Icon name="rp" />{wallet && <b key={wallet.rp}>{number.format(wallet.rp)}</b>}<span className="sr"> RP, saldo fictício</span></p>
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
        ? main(direct(phase.mode) ? 'Começar' : 'Procurar', () => void act({ type: 'startQueue' }), { 'aria-label': direct(phase.mode) ? 'Começar partida' : 'Procurar partida' })
        : main('Aguarde', () => undefined, { disabled: true, 'aria-label': 'Só quem lidera o grupo procura partida', title: 'Só quem lidera o grupo procura partida' }),
      <Pips {...phase} />,
      <>
        {usesRoles(phase.mode) && <p className="stem-roles" role="img" aria-label={`Funções: ${mine(phase).roles.map(r => ROLE[r]).join(' e ')}`}>{mine(phase).roles.map(r => <Icon key={r} name={r} />)}</p>}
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

const direct = (mode: Mode) => MODES.some(m => m.mode === mode && m.direct)
/** Na ARAM não há funções; na personalizada, a função é a do lugar. */
const usesRoles = (mode: Mode) => mode !== 'aram' && mode !== 'custom'
const mine = ({ members }: Pick<Lobby, 'members'>) => members.find(m => m.me)!
const leads = (group: Pick<Lobby, 'members'>) => mine(group).leader

function Pips({ members, limit }: Pick<Lobby, 'members' | 'limit'>) {
  return (
    <p className="pips" data-wide={limit > 5} role="img" aria-label={`Grupo com ${members.length} de ${limit}`}>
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
      {[false, true].map(direct => (
        <ul key={String(direct)} className="modes" aria-label={direct ? 'Sem fila' : 'Com fila'}>
          {MODES.filter(m => Boolean(m.direct) === direct).map(m => (
            <li key={m.mode}>
              <button onClick={() => create(m.mode)}>
                <Icon name={m.mode} /><strong>{m.name}</strong><span>{m.detail}</span>
              </button>
            </li>
          ))}
        </ul>
      ))}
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
    <section className="flyout" aria-label="Grupo" data-wide={lobby.mode === 'custom'}>
      <h2>{lobby.modeLabel}</h2>
      {lobby.notice && <p className="notice">{lobby.notice}</p>}
      {lobby.mode === 'custom' && <Teams lobby={lobby} leader={leader} />}
      <ul className="party">
        {lobby.members.map(m => (
          <li key={m.id}>
            <Avatar name={m.name} /><span>{m.name}{m.leader && <small> Líder</small>}</span>
            {usesRoles(lobby.mode) && <span className="party-roles" role="img" aria-label={m.roles.map(r => ROLE[r]).join(' e ')}>{m.roles.map(r => <Icon key={r} name={r} />)}</span>}
            {m.me ? <small>Você</small> : leader && <button className="quiet" onClick={() => void act({ type: 'kick', member: m.id })} aria-label={`Remover ${m.name}`}>Remover</button>}
          </li>
        ))}
      </ul>
      {lobby.mode === 'practice' && <p className="muted">Você contra um simulado da mesma função. Todos os campeões ficam liberados, e nada é gravado.</p>}
      {lobby.mode !== 'custom' && lobby.members.length < lobby.limit && <p className="muted">Cabem mais {lobby.limit - lobby.members.length}. {leader ? 'Convide pela lista de amigos. ' : ''}Lugares vazios ficam com jogadores simulados.</p>}
      {lobby.level && (
        <div className="field"><p>Adversários</p><Choices label="Adversários" options={LEVELS} value={lobby.level} disabled={!leader} onChange={level => void act({ type: 'setLevel', level })} /></div>
      )}
      {usesRoles(lobby.mode) && (
        <div className="roles">
          {(['Primeira função', 'Segunda função'] as const).map((label, i) => (
            <div key={label} className="field"><p>{label} <b>{ROLE[roles[i]!]}</b></p><Choices bare label={label} options={ROLES} value={roles[i]!} onChange={role => setRole(i as 0 | 1, role)} /></div>
          ))}
        </div>
      )}
      <button className="quiet" onClick={() => void act({ type: 'leaveLobby' })}>Sair do grupo</button>
    </section>
  )
}

const SEAT_ROLES = ['top', 'jungle', 'mid', 'bottom', 'support'] as const

/** Põe um simulado no lugar. Clicar no nível em uso esvazia o lugar. */
function Bot({ place, level, set }: { place: string; level: Level | null; set: (level: Level | null) => void }) {
  return (
    <span className="bot" role="group" aria-label={`Simulado em ${place}`}>
      {LEVELS.map(o => <button key={o.value} aria-pressed={level === o.value} aria-label={`Simulado ${o.label.toLowerCase()}`} title={level === o.value ? 'Esvaziar o lugar' : `Simulado ${o.label.toLowerCase()}`} onClick={() => set(level === o.value ? null : o.value)}><Icon name={o.icon} /></button>)}
    </span>
  )
}

/** Os dez lugares da personalizada. Cada pessoa troca o próprio; quem lidera cuida dos simulados. */
function Teams({ lobby, leader }: { lobby: Lobby; leader: boolean }) {
  return (
    <>
      <div className="seats">
        {[0, 5].map(from => (
          <ul key={from} aria-label={from ? 'Time violeta' : 'Time brasa'} data-side={from ? 'foe' : 'ally'}>
            {lobby.seats.slice(from, from + 5).map((seat, i) => {
              const at = from + i
              const place = `${ROLE[SEAT_ROLES[i]!]}, time ${from ? 'violeta' : 'brasa'}`
              const person = seat.kind === 'person' && lobby.members.find(m => m.id === seat.id)
              return (
                <li key={at} data-kind={seat.kind} data-me={person ? person.me : undefined}>
                  <Icon name={SEAT_ROLES[i]!} />
                  {person ? <><Avatar name={person.name} /><span>{person.name}</span></> : (
                    <>
                      <span>{seat.kind === 'bot' ? `Simulado ${LEVEL[seat.level].toLowerCase()}` : 'Vazio'}</span>
                      {leader && <Bot place={place} level={seat.kind === 'bot' ? seat.level : null} set={level => void act({ type: 'setBot', seat: at, level })} />}
                      {seat.kind === 'empty' && <button className="quiet" aria-label={`Ir para ${place}`} title="Sentar aqui" onClick={() => void act({ type: 'takeSeat', seat: at })}>Ir</button>}
                    </>
                  )}
                </li>
              )
            })}
          </ul>
        ))}
      </div>
      <label className="switch"><input type="checkbox" checked={lobby.bans} disabled={!leader} onChange={e => void act({ type: 'setBans', on: e.target.checked })} /> Com banimentos</label>
      <p className="muted">Entra no histórico, mas não rende moedas, experiência nem pontos.</p>
    </>
  )
}
