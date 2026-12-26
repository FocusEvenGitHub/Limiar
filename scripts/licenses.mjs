// Reúne as licenças do que vai dentro do aplicativo em licenses/. Rode depois de mudar dependências:
// docker compose exec -T dev node scripts/licenses.mjs
import { execFileSync } from 'node:child_process'
import { copyFileSync, existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'

const cargo = (...args) => execFileSync('cargo', args, { encoding: 'utf8', maxBuffer: 1 << 28 })
const folder = name => {
  for (let dir = process.cwd(); ; dir = dirname(dir)) {
    const path = join(dir, 'node_modules', name)
    if (existsSync(path)) return path
    if (dir === dirname(dir)) throw new Error(`${name} não instalado`)
  }
}
const texts = dir => readdirSync(dir).filter(f => /^(licen[cs]e|copying|notice|copyright|unlicense)/i.test(f) && !/\.(rs|json)$/.test(f)).sort()
  .flatMap(f => { try { return [readFileSync(join(dir, f), 'utf8').replaceAll('\r\n', '\n').trim()] } catch { return [] } })

for (const [font, file] of [['cinzel', 'OFL-Cinzel.txt'], ['instrument-sans', 'OFL-Instrument-Sans.txt']]) {
  copyFileSync(join(folder(`@fontsource-variable/${font}`), 'LICENSE'), join('licenses', file))
}

// Só o que é ligado ao executável, no Windows e no Linux: sem ferramentas de compilação nem de teste.
const used = new Set(['x86_64-pc-windows-msvc', 'x86_64-unknown-linux-gnu'].flatMap(target =>
  cargo('tree', '--locked', '-p', 'limiar', '-e', 'normal', '--target', target, '--prefix', 'none', '-f', '{p}').split('\n').map(line => line.split(' ').slice(0, 2).join(' '))))
const crates = JSON.parse(cargo('metadata', '--locked', '--format-version', '1')).packages
  .filter(p => p.source && used.has(`${p.name} v${p.version}`))
  .map(p => ({ name: `${p.name} ${p.version}`, license: p.license ?? 'ver texto', from: p.repository, texts: texts(dirname(p.manifest_path)) }))
const packages = ['react', 'react-dom', 'scheduler', '@tauri-apps/api'].map(name => {
  const dir = folder(name)
  const info = JSON.parse(readFileSync(join(dir, 'package.json'), 'utf8'))
  return { name: `${name} ${info.version}`, license: info.license, from: `https://www.npmjs.com/package/${name}`, texts: texts(dir) }
})

const all = [...packages, ...crates].sort((a, b) => a.name.localeCompare(b.name, 'en'))
const byText = new Map()
for (const item of all) for (const text of item.texts) byText.set(text, [...(byText.get(text) ?? []), item.name])
const line = '='.repeat(100)
writeFileSync('licenses/THIRD_PARTY.txt', [
  'Bibliotecas distribuídas com o Limiar, cada uma sob a própria licença. Gerado por scripts/licenses.mjs.',
  'O SQLite, embutido por libsqlite3-sys, está em domínio público (https://www.sqlite.org/copyright.html).',
  '',
  ...all.map(i => `${i.name} | ${i.license} | ${i.from ?? ''}${i.texts.length ? '' : ' | o pacote não traz o texto da licença'}`),
  ...[...byText].flatMap(([text, names]) => ['', line, names.join(', '), line, '', text]),
  '',
].join('\n'))
console.log(`${all.length} bibliotecas, ${byText.size} textos; sem texto próprio: ${all.filter(i => !i.texts.length).map(i => i.name).join(', ') || 'nenhuma'}`)
