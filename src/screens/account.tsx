import { type FormEvent, useState } from 'react'
import { fail, messageOf, useStore } from '../store'
import { transport } from '../transport'
import { RitoGomes } from '../rito-gomes'

/** Envia um formulário por vez e guarda o erro ao lado dele. Ao dar certo, a troca de tela vem pelo `View`. */
function useSend() {
  const [error, setError] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)
  const send = async (request: Parameters<typeof transport.call>[0]) => {
    setBusy(true)
    setError(null)
    await transport.call(request).catch(e => setError(messageOf(e)))
    setBusy(false)
  }
  return { error, busy, send, clear: () => setError(null) }
}

/** Tela sem conta aberta: entrar ou criar uma conta do Limiar. */
export function Entrance() {
  const [create, setCreate] = useState(false)
  const [name, setName] = useState('')
  const [password, setPassword] = useState('')
  const [visible, setVisible] = useState(false)
  const { error, busy, send, clear } = useSend()
  const submit = (event: FormEvent) => {
    event.preventDefault()
    void send({ type: create ? 'signUp' : 'signIn', name, password })
  }
  return (
    <section className="entrance">
      <h1 tabIndex={-1}>{create ? 'Criar conta' : 'Entrar no Limiar'}</h1>
      <p className="muted">A conta é só do Limiar e fica neste computador. Não use a senha da sua conta Riot.</p>
      <form onSubmit={submit}>
        <label>Nome
          <input value={name} onChange={e => setName(e.target.value)} required autoComplete="username" spellCheck={false} aria-describedby={create ? 'name-hint' : undefined} />
        </label>
        {create && <small id="name-hint">De 3 a 16 letras, números ou espaços.</small>}
        <label>Senha
          <input
            type={visible ? 'text' : 'password'} value={password} onChange={e => setPassword(e.target.value)} required
            autoComplete={create ? 'new-password' : 'current-password'} aria-describedby={create ? 'password-hint' : undefined}
          />
        </label>
        {create && <small id="password-hint">No mínimo 8 caracteres. Não há como recuperar a senha: quem a esquece perde a conta.</small>}
        <label className="check"><input type="checkbox" checked={visible} onChange={e => setVisible(e.target.checked)} /> Mostrar senha</label>
        <p className="form-error" role="alert">{error}</p>
        <button className="primary" disabled={busy}>{busy ? 'Aguarde…' : create ? 'Criar e entrar' : 'Entrar'}</button>
      </form>
      <p>
        {create ? 'Já tem uma conta?' : 'Primeira vez aqui?'}{' '}
        <button className="quiet" onClick={() => { setCreate(!create); clear() }}>{create ? 'Entrar em uma conta' : 'Criar uma conta'}</button>
      </p>
      <RitoGomes />
    </section>
  )
}

/** Trecho dos Ajustes: sair, trocar e excluir. */
export function AccountSettings() {
  const account = useStore(s => s.account)
  const [password, setPassword] = useState('')
  const { error, busy, send } = useSend()
  const erase = (event: FormEvent) => {
    event.preventDefault()
    void send({ type: 'deleteAccount', password })
  }
  return (
    <section className="account" aria-label="Conta">
      <h2>Conta</h2>
      <p>Você entrou como <strong>{account?.name}</strong>. Sair encerra o grupo, a fila ou a seleção em andamento.</p>
      <div className="account-actions">
        <button className="secondary" onClick={() => void transport.call({ type: 'signOut' }).catch(fail)}>Sair ou trocar de conta</button>
        <button className="secondary" onClick={() => void transport.openWindow().catch(fail)}>Abrir outra conta</button>
      </div>
      <details>
        <summary>Excluir esta conta</summary>
        <form onSubmit={erase}>
          <p className="muted">Apaga a conta, os ajustes e o histórico dela. Não dá para desfazer.</p>
          <label>Sua senha <input type="password" value={password} onChange={e => setPassword(e.target.value)} required autoComplete="current-password" /></label>
          <p className="form-error" role="alert">{error}</p>
          <button className="secondary" disabled={busy}>Excluir para sempre</button>
        </form>
      </details>
    </section>
  )
}
