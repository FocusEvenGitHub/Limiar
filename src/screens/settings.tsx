import { saveSettings, useLoad, useStore } from '../store'
import { get } from '../transport'
import type { Settings as Values } from '../types'

const STATUS = { simulated: 'Simulado', readOnlyDemo: 'Só leitura', unsupported: 'Sem suporte' }

export default function Settings() {
  const settings = useStore(s => s.settings)
  const startupMs = useStore(s => s.startupMs)
  const capabilities = useLoad(() => get('capabilities'))
  return (
    <section className="page">
      <h1 tabIndex={-1}>Ajustes</h1>
      <div className="options">
        <label><input type="checkbox" checked={settings.fullscreen} onChange={e => void saveSettings({ fullscreen: e.target.checked })} /> Tela cheia <kbd>F11</kbd></label>
        <label><input type="checkbox" checked={settings.matchAlert} onChange={e => void saveSettings({ matchAlert: e.target.checked })} /> Destacar na barra de tarefas quando encontrar partida</label>
        <label>Animações
          <select value={settings.motion} onChange={e => void saveSettings({ motion: e.target.value as Values['motion'] })}>
            <option value="system">Seguir o sistema</option><option value="reduced">Reduzidas</option><option value="full">Completas</option>
          </select>
        </label>
      </div>
      <h2>O que funciona nesta versão</h2>
      <table>
        <thead><tr><th>Recurso</th><th>Situação</th><th>Observação</th></tr></thead>
        <tbody>{capabilities?.map(c => <tr key={c.name}><th scope="row">{c.name}</th><td data-status={c.status}>{STATUS[c.status]}</td><td>{c.note}</td></tr>)}</tbody>
      </table>
      <h2>Sobre</h2>
      {startupMs !== null && <p className="muted">Primeira tela em {startupMs} ms.</p>}
      <p className="muted">Limiar não é endossado pela Riot Games e não reflete as opiniões da Riot Games nem de qualquer pessoa oficialmente envolvida na produção ou no gerenciamento das propriedades da Riot Games. Riot Games e todas as propriedades associadas são marcas comerciais ou marcas registradas da Riot Games, Inc.</p>
      <p className="muted" lang="en">Limiar is not endorsed by Riot Games and does not reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games and all associated properties are trademarks or registered trademarks of Riot Games, Inc.</p>
    </section>
  )
}
