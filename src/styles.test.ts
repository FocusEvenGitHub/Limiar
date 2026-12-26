import { readFileSync } from 'node:fs'
import { expect, test } from 'vitest'

const read = (path: string) => readFileSync(new URL(path, import.meta.url), 'utf8')
const classes = (css: string) => new Set([...css.replace(/\/\*[\s\S]*?\*\//g, '').matchAll(/\.([a-z][\w-]*)/g)].map(m => m[1]!))
const analytics = read('./analytics/analytics.css')

/** Peças comuns de propósito. Outro nome repetido é conflito: foi assim que a busca da seleção escondeu a da Análise. */
const SHARED = ['page', 'art', 'tabs', 'ranks', 'choices', 'presence', 'primary', 'secondary', 'quiet', 'muted', 'notice', 'sr']

test('a Análise só alcança a si mesma', () => {
  // Tudo fica dentro de um único bloco.
  let depth = 0
  const top = analytics.replace(/\/\*[\s\S]*?\*\//g, '').split('').filter(c => { if (c === '}') depth--; const out = depth === 0 && c !== '}'; if (c === '{') depth++; return out }).join('')
  expect(top.replace(/[{\s]/g, '')).toBe('.analytics')
})

test('a simulação não estiliza a Análise por acidente', () => {
  const simulation = classes(read('./styles.css') + read('./account.css'))
  const markup = read('./analytics/page.tsx') + read('./analytics/chart.tsx')
  const used = new Set([...classes(analytics), ...[...markup.matchAll(/className="([^"]+)"/g)].flatMap(m => m[1]!.split(' '))])
  expect([...used].filter(name => simulation.has(name) && !SHARED.includes(name))).toEqual([])
})
