/** Desenhos próprios, sobre a mesma máscara dos avatares. O atalho é o texto da mensagem. */
const EMOTES: Record<string, { label: string; eyes: string; mouth: string; extra?: string }> = {
  oi: { label: 'Oi', eyes: 'M13 21q2.5-3 5 0M22 21q2.5-3 5 0', mouth: 'M16 27q4 4 8 0', extra: 'M34 9l3-3M35 13h4M31 6V2' },
  festa: { label: 'Festa', eyes: 'M13 19l4 2-4 2M27 19l-4 2 4 2', mouth: 'M15 26h10q-1 6-5 6t-5-6z', extra: 'M4 8l3 3M5 15H1M35 8l-3 3M36 15h3M20 4V1' },
  uau: { label: 'Uau', eyes: 'M15.5 18v5M24.5 18v5', mouth: 'M20 26a2.6 3 0 1 0 .1 0z' },
  triste: { label: 'Triste', eyes: 'M13 20l5 2M27 20l-5 2', mouth: 'M16 30q4-4 8 0', extra: 'M13 25q-2 3 0 4 2-1 0-4z' },
  bravo: { label: 'Bravo', eyes: 'M12 18l6 4M28 18l-6 4', mouth: 'M16 29l2-2 2 2 2-2 2 2', extra: 'M31 4l2 4M37 6l-4 2M33 12l0-4' },
  valeu: { label: 'Valeu', eyes: 'M13 21h5M22 21h5', mouth: 'M16 27q4 3 8 0', extra: 'M34 13c-4-3-4-5-4-6a2 2 0 0 1 4-1 2 2 0 0 1 4 1c0 1 0 3-4 6z' },
}
export const EMOTE_KEYS = Object.keys(EMOTES)

/** Atalho da mensagem que é só um emote; `undefined` nas demais. */
export const emoteOf = (text: string) => EMOTE_KEYS.find(key => text === `:${key}:`)

export function Emote({ name, className = 'emote' }: { name: string; className?: string }) {
  const { label, eyes, mouth, extra } = EMOTES[name]!
  return (
    <svg className={className} viewBox="0 0 40 40" role="img" aria-label={`Emote: ${label}`}>
      <title>{label}</title>
      <path d="M9 17 7 5l10 7zM31 17l2-12-10 7z" fill="var(--ember)" />
      <path d="M8 14h24l-2 14-10 9-10-9z" fill="#f0e8dc" stroke="#2a2030" strokeWidth="1.2" strokeLinejoin="round" />
      <g fill="none" stroke="#2a2030" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d={eyes} /><path d={mouth} fill={name === 'festa' ? '#c2452f' : 'none'} /></g>
      {extra && <path d={extra} fill="none" stroke="var(--warn)" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" />}
    </svg>
  )
}
