import { useEffect, useRef, useState } from 'react'
import { Avatar } from './avatar'
import { PRESENCE } from './format'
import { Icon } from './icons'
import { act, saveSettings, useStore } from './store'

const ORDER = { online: 0, away: 1, inGame: 2, offline: 3 }

/** `compact`: na seleção e no carregamento começa fechado, sem alterar a preferência salva. */
export function Social({ compact }: { compact: boolean }) {
  const saved = useStore(s => s.settings.socialOpen)
  const friends = useStore(s => s.view!.friends)
  const phase = useStore(s => s.view!.phase)
  const [peek, setPeek] = useState(false)
  const [chat, setChat] = useState<string | null>(null)
  const members = phase.name === 'lobby' ? phase.members : null
  const friend = friends.find(f => f.id === chat)
  const open = compact ? peek : saved
  if (phase.name === 'inGame') return null
  return (
    <aside className="social" aria-label="Amigos" data-open={open} inert={phase.name === 'readyCheck'}>
      {open && (
        <ul>
          {friends.toSorted((a, b) => ORDER[a.presence] - ORDER[b.presence]).map(f => {
            const invited = members?.some(m => m.id === f.id)
            return (
              <li key={f.id} data-presence={f.presence}>
                <Avatar name={f.name} />
                <span>{f.name}<small>{invited ? 'No seu grupo' : PRESENCE[f.presence]}</small></span>
                <button
                  className="invite" aria-label={`Convidar ${f.name}`} disabled={!members || invited || f.presence !== 'online'}
                  title={members ? undefined : 'Crie um grupo para convidar'} onClick={() => void act({ type: 'invite', friend: f.id })}
                ><Icon name="invite" /></button>
                <button className="friend" aria-pressed={chat === f.id} aria-label={`Conversar com ${f.name}, ${PRESENCE[f.presence]}`} onClick={() => setChat(f.id)}><Icon name="chat" /></button>
              </li>
            )
          })}
        </ul>
      )}
      <button className="social-toggle" aria-expanded={open} onClick={() => (compact ? setPeek(!peek) : void saveSettings({ socialOpen: !open }))}>
        Amigos <span>{friends.filter(f => f.presence !== 'offline').length} online</span><Icon name="chevron" />
      </button>
      {open && friend && (
        <section className="chat" aria-label={`Conversa com ${friend.name}`}>
          <header><strong>Conversa com {friend.name}</strong><button aria-label="Fechar conversa" onClick={() => setChat(null)}><Icon name="close" /></button></header>
          <Conversation key={friend.id} id={friend.id} to={friend.name} />
        </section>
      )}
    </aside>
  )
}

/** Conversa com um amigo ou com a equipe. */
export function Conversation({ id, to }: { id: string; to: string }) {
  const messages = useStore(s => s.view!.messages)
  const [text, setText] = useState('')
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
        {thread.map(m => <li key={m.id} data-mine={m.mine}>{m.text}</li>)}
        {!thread.length && <li className="empty">Nenhuma mensagem ainda.</li>}
        <li ref={end} className="end" aria-hidden />
      </ol>
      <form onSubmit={send}>
        <input value={text} onChange={e => setText(e.target.value)} maxLength={500} placeholder="Mensagem" aria-label={`Mensagem para ${to}`} />
        <button className="quiet">Enviar</button>
      </form>
    </>
  )
}

export function TeamChat({ id }: { id: string }) {
  return <section className="chat team-chat" aria-label="Conversa da equipe"><header><strong>Conversa da equipe</strong></header><Conversation id={id} to="a equipe" /></section>
}
