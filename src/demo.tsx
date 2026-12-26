import { simulate, useStore } from './store'
import type { Fault } from './types'

const FAULTS: [Fault, string][] = [
  ['disconnect', 'Derrubar a conexão'],
  ['outOfOrder', 'Eventos fora de ordem'],
  ['duplicate', 'Evento duplicado'],
  ['unknownEvent', 'Evento desconhecido'],
  ['toggleVersion', 'Alternar versão incompatível'],
]

export function DemoPanel() {
  const d = useStore(s => s.view?.diagnostics)
  return (
    <details className="demo">
      <summary>Demonstração</summary>
      <div>
        <p className="muted">Provoca falhas de conexão para mostrar como o Limiar se recupera. Tudo é simulado, e nada é enviado ao League of Legends.</p>
        {FAULTS.map(([fault, label]) => <button key={fault} onClick={() => void simulate(fault)}>{label}</button>)}
        {d && (
          <dl>
            <dt>Aplicados</dt><dd>{d.applied}</dd>
            <dt>Descartados</dt><dd data-testid="stale">{d.stale}</dd>
            <dt>Desconhecidos</dt><dd data-testid="unknown">{d.unknown}</dd>
            <dt>Ressincronizações</dt><dd data-testid="resyncs">{d.resyncs}</dd>
          </dl>
        )}
      </div>
    </details>
  )
}
