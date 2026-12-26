import { useEffect, useRef, useState } from 'react'
import { PRESENCE } from './format'
import { act, saveSettings, useStore } from './store'
import type { Friend } from './types'

const ORDER = { online: 0, away: 1, inGame: 2, offline: 3 }

export function Social() {
  const open = useStore(s => s.settings.socialOpen)
  const friends = useStore(s => s.view!.friends)
  const phase = useStore(s => s.view!.phase)
  const [chat, setChat] = useState<string | null>(null)
  const inGame = phase.name === 'inGame'
  const members = phase.name === 'lobby' ? phase.members : null
  const friend = friends.find(f => f.id === chat)
  const online = friends.filter(f => f.presence !== 'offline').length
  if (inGame) return null
  return (
    <aside className="social" aria-label="Amigos" data-open={open}>
      <button className="social-toggle" aria-expanded={open} onClick={() => void saveSettings({ socialOpen: !open })}>
        Amigos <span>{online} online</span>
      </button>
      {open && (friend ? <Chat friend={friend} onBack={() => setChat(null)} /> : (
        <ul>
          {friends.toSorted((a, b) => ORDER[a.presence] - ORDER[b.presence]).map(f => (
            <li key={f.id}>
              <button className="friend" onClick={() => setChat(f.id)} aria-label={`Conversar com ${f.name}, ${PRESENCE[f.presence]}`}>
                <i data-presence={f.presence} />
                <span>{f.name}<small>{PRESENCE[f.presence]}</small></span>
              </button>
              {members && f.presence === 'online' && !members.some(m => m.id === f.id) && (
                <button className="quiet" onClick={() => void act({ type: 'invite', friend: f.id })} aria-label={`Convidar ${f.name}`}>Convidar</button>
              )}
            </li>
          ))}
        </ul>
      ))}
    </aside>
  )
}

function Chat({ friend, onBack }: { friend: Friend; onBack: () => void }) {
  const messages = useStore(s => s.view!.messages)
  const [text, setText] = useState('')
  const end = useRef<HTMLLIElement>(null)
  const mine = messages.filter(m => m.friendId === friend.id)
  useEffect(() => { void end.current?.scrollIntoView({ block: 'nearest' }) }, [mine.length])
  const send = (event: React.FormEvent) => {
    event.preventDefault()
    if (!text.trim()) return
    void act({ type: 'sendMessage', friend: friend.id, text })
    setText('')
  }
  return (
    <section className="chat" aria-label={`Conversa com ${friend.name}`}>
      <header><button className="quiet" onClick={onBack}>Voltar</button><strong>{friend.name}</strong></header>
      <ol aria-live="polite">
        {mine.map(m => <li key={m.id} data-mine={m.mine}>{m.text}</li>)}
        {!mine.length && <li className="empty">Nenhuma mensagem ainda.</li>}
        <li ref={end} className="end" aria-hidden />
      </ol>
      <form onSubmit={send}>
        <input value={text} onChange={e => setText(e.target.value)} maxLength={500} placeholder="Mensagem" aria-label={`Mensagem para ${friend.name}`} />
        <button className="quiet">Enviar</button>
      </form>
    </section>
  )
}
