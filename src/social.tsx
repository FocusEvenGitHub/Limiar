import { useEffect, useRef, useState } from 'react'
import { Avatar } from './avatar'
import { Presence } from './controls'
import { PRESENCE } from './format'
import { EMOTE_KEYS, Emote, emoteOf } from './emote'
import { Icon } from './icons'
import { act, messageOf, saveSettings, useStore } from './store'
import { transport } from './transport'

const ORDER = { online: 0, inParty: 1, inGame: 2, offline: 3 }

/** `compact`: na seleção e no carregamento começa fechado, sem alterar a preferência salva. */
export function Social({ compact }: { compact: boolean }) {
  const saved = useStore(s => s.settings.socialOpen)
  const contacts = useStore(s => s.view!.friends)
  const chat = useStore(s => s.view!.chat)
  const phase = useStore(s => s.view!.phase)
  const [peek, setPeek] = useState(false)
  const open = compact ? peek : saved
  const friends = contacts.filter(f => f.relation === 'friend')
  const requests = contacts.filter(f => f.relation !== 'friend')
  // Só quem lidera um grupo com vaga convida.
  const group = phase.name === 'lobby' && phase.members.length < phase.limit && phase.members.some(m => m.me && m.leader) ? phase : null
  const friend = friends.find(f => f.id === chat)
  const news = contacts.reduce((sum, f) => sum + f.unread + (f.relation === 'incoming' ? 1 : 0), 0)
  // Com o painel fechado a conversa não está à vista: o que chegar conta como não lido.
  useEffect(() => { if (!open && chat) void transport.call({ type: 'command', command: { type: 'openChat', friend: null } }).catch(() => undefined) }, [open, chat])
  return (
    <aside className="social" aria-label="Amigos" data-open={open} inert={phase.name === 'readyCheck'}>
      <Presence>{open && (
        <div className="drawer">
          <AddFriend />
          <ul>
            {requests.map(f => (
              <li key={f.id}>
                <Avatar name={f.name} />
                <span>{f.name}<small>{f.relation === 'incoming' ? 'Quer ser seu amigo' : 'Pedido enviado'}</small></span>
                {f.relation === 'incoming' && <button className="answer" aria-label={`Aceitar ${f.name}`} title="Aceitar" onClick={() => void act({ type: 'answerFriend', friend: f.id, accept: true })}><Icon name="check" /></button>}
                <button
                  className="answer" aria-label={f.relation === 'incoming' ? `Recusar ${f.name}` : `Cancelar pedido a ${f.name}`} title={f.relation === 'incoming' ? 'Recusar' : 'Cancelar pedido'}
                  onClick={() => void act(f.relation === 'incoming' ? { type: 'answerFriend', friend: f.id, accept: false } : { type: 'removeFriend', friend: f.id })}
                ><Icon name="close" /></button>
              </li>
            ))}
            {friends.toSorted((a, b) => ORDER[a.presence] - ORDER[b.presence]).map(f => (
              <li key={f.id} data-presence={f.presence}>
                <Avatar name={f.name} />
                <span>{f.name}<small>{PRESENCE[f.presence]}</small></span>
                {group && f.presence === 'online' && (group.invited.includes(f.id)
                  ? <small>Convite enviado</small>
                  : <button className="answer" aria-label={`Convidar ${f.name}`} title="Convidar para o grupo" onClick={() => void act({ type: 'invite', friend: f.id })}><Icon name="invite" /></button>)}
                {f.unread > 0 && <b className="badge">{f.unread}</b>}
                <button
                  className="friend" aria-pressed={chat === f.id} aria-label={`Conversar com ${f.name}, ${PRESENCE[f.presence]}${f.unread ? `, ${f.unread} não lidas` : ''}`}
                  onClick={() => void act({ type: 'openChat', friend: f.id })}
                ><Icon name="chat" /></button>
              </li>
            ))}
          </ul>
          {!contacts.length && <p className="social-empty">Você ainda não tem amigos. Em Ajustes, abra outra conta em uma nova janela e peça amizade pelo nome.</p>}
        </div>
      )}</Presence>
      <button className="social-toggle" aria-expanded={open} onClick={() => (compact ? setPeek(!peek) : void saveSettings({ socialOpen: !open }))}>
        Amigos {news > 0 && <b className="badge" aria-label={`${news} novidades`}>{news}</b>}
        <span>{friends.filter(f => f.presence !== 'offline').length} online</span><Icon name="chevron" />
      </button>
      {open && friend && <FriendChat key={friend.id} id={friend.id} name={friend.name} />}
    </aside>
  )
}

function AddFriend() {
  const [name, setName] = useState('')
  const [error, setError] = useState<string | null>(null)
  const send = (event: React.FormEvent) => {
    event.preventDefault()
    transport.call({ type: 'command', command: { type: 'requestFriend', name } }).then(() => { setName(''); setError(null) }, e => setError(messageOf(e)))
  }
  return (
    <form className="add-friend" onSubmit={send}>
      <input value={name} onChange={e => setName(e.target.value)} required placeholder="Nome da conta" aria-label="Adicionar amigo pelo nome" spellCheck={false} autoComplete="off" />
      <button className="quiet">Adicionar</button>
      <p className="form-error" role="alert">{error}</p>
    </form>
  )
}

function FriendChat({ id, name }: { id: string; name: string }) {
  const [removing, setRemoving] = useState(false)
  return (
    <section className="chat" aria-label={`Conversa com ${name}`}>
      <header>
        <strong>Conversa com {name}</strong>
        <button aria-label={`Desfazer amizade com ${name}`} title="Desfazer amizade" aria-expanded={removing} onClick={() => setRemoving(!removing)}><Icon name="unfriend" /></button>
        <button aria-label="Fechar conversa" onClick={() => void act({ type: 'openChat', friend: null })}><Icon name="close" /></button>
      </header>
      {removing && (
        <p className="confirm" role="alert">
          Desfazer a amizade apaga esta conversa nas duas contas.
          <button className="quiet" onClick={() => void act({ type: 'removeFriend', friend: id })}>Desfazer</button>
          <button className="quiet" onClick={() => setRemoving(false)}>Manter</button>
        </p>
      )}
      <Conversation id={id} to={name} empty="Nenhuma mensagem ainda. A conversa fica guardada neste computador, sem criptografia." />
    </section>
  )
}

/** Conversa com um amigo ou com a equipe. */
export function Conversation({ id, to, empty = 'Nenhuma mensagem ainda.' }: { id: string; to: string; empty?: string }) {
  const messages = useStore(s => s.view!.messages)
  const [text, setText] = useState('')
  const [emotes, setEmotes] = useState(false)
  const end = useRef<HTMLLIElement>(null)
  const thread = messages.filter(m => m.friendId === id)
  useEffect(() => { void end.current?.scrollIntoView({ block: 'nearest' }) }, [thread.length])
  const send = (event: React.FormEvent) => {
    event.preventDefault()
    if (!text.trim()) return
    void act({ type: 'sendMessage', friend: id, text })
    setText('')
  }
  return (
    <>
      <ol aria-live="polite">
        {thread.map(m => <li key={m.id} data-mine={m.mine}>{!m.mine && m.sender && <small>{m.sender}: </small>}{emoteOf(m.text) ? <Emote name={emoteOf(m.text)!} /> : m.text}</li>)}
        {!thread.length && <li className="empty">{empty}</li>}
        <li ref={end} className="end" aria-hidden />
      </ol>
      <Presence>{emotes && (
        <div className="emotes" role="group" aria-label="Emotes" onKeyDown={e => { if (e.key === 'Escape') setEmotes(false) }}>
          {EMOTE_KEYS.map(key => <button key={key} onClick={() => { void act({ type: 'sendMessage', friend: id, text: `:${key}:` }); setEmotes(false) }}><Emote name={key} /></button>)}
        </div>
      )}</Presence>
      <form onSubmit={send}>
        <button type="button" aria-label="Emotes" title="Emotes" aria-expanded={emotes} onClick={() => setEmotes(!emotes)}><Icon name="emote" /></button>
        <input value={text} onChange={e => setText(e.target.value)} maxLength={500} placeholder="Mensagem" aria-label={`Mensagem para ${to}`} />
        <button className="quiet">Enviar</button>
      </form>
    </>
  )
}

export function TeamChat({ id }: { id: string }) {
  return <section className="chat team-chat" aria-label="Conversa da equipe"><header><strong>Conversa da equipe</strong></header><Conversation id={id} to="a equipe" /></section>
}
