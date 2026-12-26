import { type Choice, Choices } from '../controls'
import { DemoPanel } from '../demo'
import { RitoGomes } from '../rito-gomes'
import { saveSettings, useStore } from '../store'
import { AccountSettings } from './account'
import type { Settings as Values } from '../types'

const MOTION: Choice<Values['motion']>[] = [{ value: 'system', label: 'Seguir o sistema' }, { value: 'reduced', label: 'Reduzidas' }, { value: 'full', label: 'Completas' }]

export default function Settings() {
  const settings = useStore(s => s.settings)
  const startupMs = useStore(s => s.startupMs)
  return (
    <section className="page">
      <h1 tabIndex={-1}>Ajustes</h1>
      <div className="options">
        <label className="switch"><input type="checkbox" checked={settings.fullscreen} onChange={e => void saveSettings({ fullscreen: e.target.checked })} /> Tela cheia <kbd>F11</kbd></label>
        <label className="switch"><input type="checkbox" checked={settings.matchAlert} onChange={e => void saveSettings({ matchAlert: e.target.checked })} /> Destacar na barra de tarefas quando encontrar partida</label>
        <div className="field"><p>Animações</p><Choices label="Animações" options={MOTION} value={settings.motion} onChange={motion => void saveSettings({ motion })} /></div>
        <p>Fundo da Home: {settings.backdrop ? 'o visual que você escolheu na Coleção. ' : 'as cenas do Limiar. Na Coleção, dá para usar um visual.'}
          {settings.backdrop && <button className="quiet" onClick={() => void saveSettings({ backdrop: '' })}>Usar as cenas do Limiar</button>}
        </p>
      </div>
      <AccountSettings />
      <DemoPanel />
      <h2>Sobre</h2>
      <p>Limiar é um projeto educacional, independente e não oficial. O conceito visual é inspirado no redesign publicado pela Studio Fifty.</p>
      <RitoGomes />
      <p className="muted">A Rito Gomes só existe nesta demonstração: é uma brincadeira com o nome da Riot Games, que não participa do projeto.</p>
      {startupMs !== null && <p className="muted">Primeira tela em {startupMs} ms.</p>}
      <p className="muted">Limiar não é endossado pela Riot Games e não reflete as opiniões da Riot Games nem de qualquer pessoa oficialmente envolvida na produção ou no gerenciamento das propriedades da Riot Games. Riot Games e todas as propriedades associadas são marcas comerciais ou marcas registradas da Riot Games, Inc.</p>
      <p className="muted" lang="en">Limiar is not endorsed by Riot Games and does not reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games and all associated properties are trademarks or registered trademarks of Riot Games, Inc.</p>
      <p className="muted">Código sob a licença Apache-2.0, que não cobre marcas, personagens e imagens da Riot Games. As fontes e bibliotecas mantêm as próprias licenças: veja NOTICE e a pasta licenses.</p>
    </section>
  )
}
