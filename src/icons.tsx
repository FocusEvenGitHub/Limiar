/** Ícones próprios, no traço inclinado do Limiar. Nenhum vem do cliente oficial. */
const PATHS = {
  home: <><path d="M3.5 11.5 12 4l8.5 7.5" /><path d="M6 10v10h12V10" /><path d="M12.8 14.5 11.2 20" className="accent" /></>,
  clash: <><path d="M7 4h10v5a5 5 0 0 1-10 0z" /><path d="M7 6H4a4 4 0 0 0 3.6 4.5M17 6h3a4 4 0 0 1-3.6 4.5" /><path d="M12 14v4M8 20h8" /></>,
  bag: <><path d="M5 11a7 7 0 0 1 14 0v10H5z" /><path d="M9 4.5V2.5h6v2M5 14h14M9.5 14v3h5v-3M2.5 13v6M21.5 13v6" /></>,
  store: <><path d="M4 9 6 4h12l2 5" /><path d="M4 9v1.5a2.7 2.7 0 0 0 5.3 0 2.7 2.7 0 0 0 5.4 0 2.7 2.7 0 0 0 5.3 0V9z" /><path d="M5.5 13.5V20h13v-6.5M10 20v-4h4v4" /></>,
  gear: <><circle cx="12" cy="12" r="3.2" /><path d="M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.2 2.2M16.2 16.2l2.2 2.2M18.4 5.6l-2.2 2.2M7.8 16.2l-2.2 2.2" /><circle cx="12" cy="12" r="6.5" /></>,
}
export type IconName = keyof typeof PATHS

export function Icon({ name }: { name: IconName }) {
  return <svg className="icon" viewBox="0 0 24 24" aria-hidden>{PATHS[name]}</svg>
}
