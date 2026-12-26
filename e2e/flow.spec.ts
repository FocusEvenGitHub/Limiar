import { type Page, expect, test as base } from '@playwright/test'

/** Sem rede externa: prova também que a interface funciona com a arte de reserva. */
const test = base.extend({
  page: async ({ page }, use) => {
    const errors: string[] = []
    page.on('pageerror', error => errors.push(error.message))
    if (!process.env.SHOTS) await page.route('https://ddragon.leagueoflegends.com/**', route => route.abort())
    await page.goto('/')
    await expect(page.getByRole('heading', { name: 'O que vamos jogar?' })).toBeVisible()
    await use(page)
    expect(errors).toEqual([])
  },
})

const heading = (page: Page, name: string | RegExp) => expect(page.getByRole('heading', { level: 1, name })).toBeVisible({ timeout: 20_000 })
const click = (page: Page, name: string | RegExp) => page.getByRole('button', { name, exact: typeof name === 'string' }).click()
const shot = async (page: Page, name: string) => {
  if (!process.env.SHOTS) return
  await page.waitForTimeout(1200)
  await page.screenshot({ path: `${process.env.SHOTS}/${name}.png` })
}

async function reachReadyCheck(page: Page) {
  await click(page, /Escolha alternada/)
  await heading(page, 'Escolha alternada')
  await click(page, 'Procurar partida')
  await heading(page, 'Partida encontrada')
}

async function choose(page: Page, name: string) {
  await page.getByRole('searchbox', { name: 'Buscar campeão' }).fill(name)
  await page.locator('.picker .grid button').first().click()
}

test('percorre o ciclo inteiro e registra a partida', async ({ page }) => {
  await shot(page, '01-home')
  await click(page, /Escolha alternada/)
  await click(page, 'Convidar Marola')
  await expect(page.locator('.party')).toContainText('Marola')
  await shot(page, '02-lobby')
  await click(page, 'Procurar partida')
  await heading(page, 'Procurando partida')
  await heading(page, 'Partida encontrada')
  await shot(page, '04-aceite')
  await click(page, 'Aceitar')
  await heading(page, 'Escolha um banimento')
  await choose(page, 'Zed')
  await shot(page, '05-ban')
  await click(page, 'Banir Zed')
  await heading(page, 'Sua vez de escolher')
  await choose(page, 'Teemo')
  await shot(page, '06-escolha')
  await click(page, 'Confirmar Teemo')
  await page.getByRole('list', { name: 'Visuais' }).getByRole('button').nth(1).click()
  await expect(page.getByRole('list', { name: 'Visuais' }).getByRole('button').nth(1)).toHaveAttribute('aria-pressed', 'true')
  await shot(page, '07-ajustes')
  await heading(page, 'Partida em andamento')
  await expect(page.getByRole('complementary', { name: 'Amigos' })).toBeHidden()
  await click(page, 'Encerrar partida simulada')
  await heading(page, /Vitória|Derrota/)
  await shot(page, '09-resultado')
  await click(page, 'Voltar ao início')
  await click(page, 'Perfil')
  await expect(page.locator('.history li')).toHaveCount(1)
  await expect(page.locator('.history li')).toContainText('Teemo')
  await shot(page, '10-perfil')
})

test('não aceitar devolve ao lobby com explicação', async ({ page }) => {
  await reachReadyCheck(page)
  await click(page, 'Recusar')
  await heading(page, 'Escolha alternada')
  await click(page, 'Procurar partida')
  await heading(page, 'Partida encontrada')
  await expect(page.getByText('A partida não foi aceita a tempo')).toBeVisible({ timeout: 16_000 })
})

test('queda bloqueia ações e volta ao estado real', async ({ page }) => {
  await reachReadyCheck(page)
  await click(page, 'Aceitar')
  await page.getByText('Demonstração', { exact: true }).click()
  await click(page, 'Derrubar a conexão')
  await expect(page.getByText('Conexão perdida')).toBeVisible()
  await expect(page.getByText('Conexão perdida')).toBeHidden({ timeout: 8_000 })
  await heading(page, /banimento/)
})

test('eventos ruins são contados e versão incompatível bloqueia ações', async ({ page }) => {
  await page.getByText('Demonstração', { exact: true }).click()
  await click(page, 'Eventos fora de ordem')
  await expect(page.getByTestId('resyncs')).toHaveText('2')
  await click(page, 'Evento duplicado')
  await click(page, 'Evento desconhecido')
  await expect(page.getByTestId('unknown')).toHaveText('1')
  await expect(page.getByTestId('stale')).toHaveText('2')
  await click(page, 'Alternar versão incompatível')
  await expect(page.getByRole('status')).toContainText('não suportada')
  await click(page, /ARAM/)
  await expect(page.getByRole('alert')).toContainText('bloqueadas')
  await click(page, 'Alternar versão incompatível')
  await click(page, /ARAM/)
  await heading(page, 'ARAM')
})

test('chat, painel social e páginas', async ({ page }) => {
  await click(page, /Conversar com Marola/)
  await page.getByRole('textbox', { name: 'Mensagem para Marola' }).fill('  bora  ')
  await click(page, 'Enviar')
  await expect(page.locator('.chat ol')).toContainText('bora')
  await page.getByRole('button', { name: /^Amigos/ }).click()
  await expect(page.locator('.chat')).toBeHidden()
  await click(page, 'Coleção')
  await page.getByRole('searchbox').fill('kaisa')
  await expect(page.locator('.grid li')).toHaveCount(1)
  await page.getByRole('searchbox').fill('')
  await shot(page, '11-colecao')
  await click(page, 'Clash')
  await expect(page.getByText('use o cliente oficial')).toBeVisible()
  await click(page, 'Ajustes')
  await expect(page.getByText('Limiar is not endorsed by Riot Games')).toBeVisible()
  await page.getByLabel('Animações').selectOption('reduced')
  await expect(page.locator('html')).toHaveAttribute('data-motion', 'reduced')
  expect(await page.locator('.leaf-left').evaluate(e => getComputedStyle(e).transitionDuration)).toBe('0s')
  await shot(page, '12-ajustes')
})

for (const [width, height] of [[1024, 640], [2560, 1440]] as const) {
  test(`seleção cabe em ${width}×${height}`, async ({ page }) => {
    await page.setViewportSize({ width, height })
    await shot(page, `${width}-home`)
    await reachReadyCheck(page)
    await click(page, 'Aceitar')
    await heading(page, 'Escolha um banimento')
    await choose(page, 'Ahri')
    await expect(page.getByRole('button', { name: 'Banir Ahri' })).toBeInViewport({ ratio: 1 })
    await expect(page.locator('.team[data-side=foe] li').last()).toBeInViewport({ ratio: 1 })
    await expect(page.locator('.team[data-side=ally] li').first()).toBeInViewport({ ratio: 1 })
    expect(await page.locator('.app').evaluate(e => { e.scrollLeft = 500; return e.scrollLeft })).toBe(0)
    await shot(page, `${width}-selecao`)
  })
}
