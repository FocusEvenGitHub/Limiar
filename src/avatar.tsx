const EARS = ['M10 17 7 4l10 7zM30 17l3-13-10 7z', 'M9 18C2 12 5 6 8 3c1 5 4 8 8 9zM31 18c7-6 4-12 1-15-1 5-4 8-8 9z', 'M12 12 14 3l6 6 6-6 2 9z']
const FACES = ['M8 14h24l-3 14-9 8-9-8z', 'M9 13q11-6 22 0v11q-3 9-11 12-8-3-11-12z', 'M7 15l13-5 13 5-4 9-3 9H14l-3-9z']
const EYES = ['M12 20l6 3-5 1zM28 20l-6 3 5 1z', 'M12 21h5v2h-5zM23 21h5v2h-5z', 'M14 19l2 3-2 3-2-3zM26 19l2 3-2 3-2-3z']

/** Máscara própria, sempre a mesma para o mesmo nome. */
export function Avatar({ name }: { name: string }) {
  const hash = [...name].reduce((h, c) => (h * 31 + c.charCodeAt(0)) >>> 0, 7)
  const hue = 300 + (hash % 110)
  return (
    <svg className="avatar" viewBox="0 0 40 40" aria-hidden>
      <rect width="40" height="40" fill={`hsl(${hue} 32% 24%)`} />
      <path d={EARS[(hash >>> 3) % 3]} fill={`hsl(${hue + 20} 45% 48%)`} />
      <path d={FACES[(hash >>> 6) % 3]} fill="#f0e8dc" />
      <path d={EYES[(hash >>> 9) % 3]} fill={`hsl(${hue} 40% 18%)`} />
      <path d="M20 26l2 4h-4z" fill={`hsl(${hue + 20} 60% 50%)`} />
    </svg>
  )
}
