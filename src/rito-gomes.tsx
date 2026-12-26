import mark from './assets/rito-gomes.svg'

/** Assinatura do estúdio fictício. O aviso faz parte dela: nunca aparece sem dizer que é brincadeira. */
export function RitoGomes() {
  return (
    <p className="rito">
      <img src={mark} alt="" />
      <span><strong>Rito Gomes</strong><small>Estúdio fictício, sem vínculo com a Riot Games.</small></span>
    </p>
  )
}
