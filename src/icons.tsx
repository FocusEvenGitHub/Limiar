/** Ícones próprios, no traço inclinado do Limiar. Nenhum vem do cliente oficial. */
const PATHS = {
  home: <><path d="M3.5 11.5 12 4l8.5 7.5" /><path d="M6 10v10h12V10" /><path d="M12.8 14.5 11.2 20" className="accent" /></>,
  clash: <><path d="M7 4h10v5a5 5 0 0 1-10 0z" /><path d="M7 6H4a4 4 0 0 0 3.6 4.5M17 6h3a4 4 0 0 1-3.6 4.5" /><path d="M12 14v4M8 20h8" /></>,
  chart: <><path d="M4 3.5V20h16.5" /><path d="M7.5 15.5 11 10.5l3.5 3L19.5 6" className="accent" /></>,
  bag: <><path d="M5 11a7 7 0 0 1 14 0v10H5z" /><path d="M9 4.5V2.5h6v2M5 14h14M9.5 14v3h5v-3M2.5 13v6M21.5 13v6" /></>,
  store: <><path d="M4 9 6 4h12l2 5" /><path d="M4 9v1.5a2.7 2.7 0 0 0 5.3 0 2.7 2.7 0 0 0 5.4 0 2.7 2.7 0 0 0 5.3 0V9z" /><path d="M5.5 13.5V20h13v-6.5M10 20v-4h4v4" /></>,
  ip: <path d="M12 2.5 18.5 12 12 21.5 5.5 12zM12 7l3 5-3 5-3-5z" />,
  rp: <><path d="M12 3 20 7.5v9L12 21l-8-4.5v-9z" /><path d="M9 16V8.5h6L12 12l3.5 4" /></>,
  invite: <><circle cx="9.5" cy="8" r="3.5" /><path d="M3 20v-2.5a4 4 0 0 1 4-4h5a4 4 0 0 1 4 4V20M19 6v6M16 9h6" /></>,
  unfriend: <><circle cx="9.5" cy="8" r="3.5" /><path d="M3 20v-2.5a4 4 0 0 1 4-4h5a4 4 0 0 1 4 4V20M16 9h6" /></>,
  check: <path d="m5 12.5 4.5 4.5L19 7" />,
  chat: <><path d="M4 4.5h16v11.5H11L6.5 20v-4H4z" /><path d="M8 8.5h8M8 12h5" /></>,
  emote: <><path d="M5 8l2-5 4 3h2l4-3 2 5-1 8-6 5-6-5z" /><path d="M9 11.5h1M14 11.5h1M10 15q2 1.5 4 0" className="accent" /></>,
  close: <path d="m6 6 12 12M18 6 6 18" />,
  chevron: <path d="m5 15 7-7 7 7" />,
  top: <path d="M5 19V5h14M9 19h10V9" />,
  jungle: <path d="M12 21C5 16 5 9 12 3c7 6 7 13 0 18zM12 21V10" />,
  mid: <path d="M5 19 19 5M5 11V5h6M19 13v6h-6" />,
  bottom: <><circle cx="12" cy="12" r="6.5" /><path d="M12 2.5v5M12 16.5v5M2.5 12h5M16.5 12h5" /></>,
  support: <path d="M12 3l7.5 3v6c0 5-3.5 7.5-7.5 9-4-1.5-7.5-4-7.5-9V6zM12 8.5v7M8.5 12h7" />,
  fill: <path d="M12 4v16M5 8l14 8M19 8 5 16" />,
  fighter: <path d="M5 4l12 12M19 4L7 16M4 17l3 3M20 17l-3 3M15 18l3-3M9 18l-3-3" />,
  tank: <path d="M12 3l8 3v6c0 5-4 7.5-8 9-4-1.5-8-4-8-9V6z" />,
  mage: <path d="M12 3l2.5 6.5L21 12l-6.5 2.5L12 21l-2.5-6.5L3 12l6.5-2.5z" />,
  assassin: <path d="M18 3l-8 9 2 2 8-9V3zM8 12l4 4M9.5 14.5L4 20" />,
  heart: <path d="M12 20C5 15 3 12 3 8.5A4.5 4.5 0 0 1 12 7a4.5 4.5 0 0 1 9 1.5C21 12 19 15 12 20z" />,
  search: <><circle cx="10.5" cy="10.5" r="6" /><path d="m15 15 5.5 5.5" className="accent" /></>,
  helm: <><path d="M12 2.5c5 0 7.5 3.5 7.5 8v5L15 21.5V13h2v-2.5H7V13h2v8.5l-4.5-6v-5c0-4.5 2.5-8 7.5-8z" /><path d="M12 13v5.5" className="accent" /></>,
  conqueror: <><path d="M12 2.5 14.5 8v7L12 17.5 9.5 15V8z" /><path d="M5 13.5c1.5 4.5 4 7 7 8 3-1 5.5-3.5 7-8" className="accent" /></>,
  electrocute: <><path d="M13.5 2.5 6.5 13h5l-1 8.5 7-11h-5z" /><path d="M3.5 6.5 6 8M20.5 17.5 18 16" className="accent" /></>,
  aery: <><path d="M12 21c-1-5-4.5-6-8.5-6 .5-5 4-6.5 8.5-3 4.5-3.5 8-2 8.5 3-4 0-7.5 1-8.5 6z" /><path d="M12 3v4.5M10 5.5h4" className="accent" /></>,
  guardian: <><path d="M12 3 19 6.5V13c0 4-3 6.5-7 8.5-4-2-7-4.5-7-8.5V6.5z" /><path d="M8.5 12.5 12 9l3.5 3.5L12 16z" className="accent" /></>,
  gear: <><circle cx="12" cy="12" r="3.2" /><path d="M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.2 2.2M16.2 16.2l2.2 2.2M18.4 5.6l-2.2 2.2M7.8 16.2l-2.2 2.2" /><circle cx="12" cy="12" r="6.5" /></>,
}
export type IconName = keyof typeof PATHS

export function Icon({ name }: { name: IconName }) {
  return <svg className="icon" viewBox="0 0 24 24" aria-hidden>{PATHS[name]}</svg>
}
