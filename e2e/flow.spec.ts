import { type Page, expect, test as base } from '@playwright/test'

const PASSWORD = 'senha-de-teste'

async function fill(page: Page, name: string, password = PASSWORD) {
  await page.getByLabel('Nome').fill(name)
  await page.getByLabel('Senha', { exact: true }).fill(password)
}
const home = (page: Page) => expect(page.getByRole('button', { name: 'Jogar', exact: true })).toBeVisible()

async function signUp(page: Page, name: string) {
  await page.getByRole('button', { name: 'Criar uma conta' }).click()
  await fill(page, name)
  await page.getByRole('button', { name: 'Criar e entrar' }).click()
  await home(page)
}

async function signIn(page: Page, name: string, password = PASSWORD) {
  await fill(page, name, password)
  await page.getByRole('button', { name: 'Entrar', exact: true }).click()
}

/** Sem rede externa: prova também que a interface funciona com a arte de reserva. */
const test = base.extend({
  page: async ({ page }, use) => {
    const errors: string[] = []
    page.on('pageerror', error => errors.push(error.message))
    // Avisos do React, como chaves repetidas; imagens bloqueadas de propósito não contam.
    page.on('console', message => { if (message.type() === 'error' && !message.text().includes('Failed to load resource')) errors.push(message.text()) })
    if (!process.env.SHOTS) await page.route('https://ddragon.leagueoflegends.com/**', route => route.abort())
    await page.goto(`/?world=${crypto.randomUUID()}`)
    await signUp(page, 'Visitante')
    await use(page)
    await expect(page.locator('main')).toHaveCount(1)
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

async function openLobby(page: Page, mode: RegExp) {
  await click(page, 'Jogar')
  await page.getByRole('region', { name: 'Modos de jogo' }).getByRole('button', { name: mode }).click()
  await expect(page.getByRole('region', { name: 'Grupo' })).toBeVisible()
}

const found = (page: Page) => page.getByRole('alertdialog', { name: 'Partida encontrada' })

async function reachReadyCheck(page: Page) {
  await openLobby(page, /Escolha alternada/)
  await click(page, 'Procurar partida')
  await expect(found(page)).toBeVisible({ timeout: 10_000 })
}

async function choose(page: Page, name: string) {
  await page.getByRole('searchbox', { name: 'Buscar campeão' }).fill(name)
  await page.locator('.picker .grid button').first().click()
}

test('percorre o ciclo inteiro e registra a partida', async ({ page }) => {
  await shot(page, '01-home')
  await openLobby(page, /Escolha alternada/)
  await shot(page, '02-grupo')
  await click(page, 'Procurar partida')
  await expect(page.getByRole('img', { name: 'Grupo com 1 de 5' })).toBeVisible()
  // A fila não prende o jogador: dá para navegar enquanto espera.
  await click(page, 'Coleção')
  await heading(page, 'Coleção')
  await shot(page, '03-fila')
  await expect(found(page)).toBeVisible({ timeout: 10_000 })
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
  await page.getByRole('textbox', { name: 'Mensagem para a equipe' }).fill('boa')
  await page.keyboard.press('Enter')
  await expect(page.locator('.team-chat')).toContainText('boa')
  await expect(page.locator('.bans li .art')).toHaveCount(10)
  await shot(page, '07-ajustes')
  await heading(page, /Vitória|Derrota/)
  expect(await page.locator('.leaf-left').evaluate(e => getComputedStyle(e).animationName)).toBe('cover-left')
  await expect(page.getByText('duração simulada')).toBeVisible()
  await expect(page.locator('.post .banner em')).toHaveCount(5)
  await expect(page.locator('.rewards')).toContainText(/\+(250|150) IP/)
  const win = await page.getByRole('heading', { name: 'Vitória' }).isVisible()
  await expect(page.locator('.wallet')).toContainText(win ? '1.750' : '1.650')
  await expect(page.locator('.chip em')).toHaveText(win ? '2' : '1')
  await shot(page, '09-resultado')
  await click(page, 'Placar completo')
  await expect(page.locator('.post tbody tr')).toHaveCount(10)
  await click(page, 'Voltar ao início')
  await click(page, 'Perfil')
  await expect(page.locator('.history li')).toHaveCount(1)
  await expect(page.locator('.history li')).toContainText('Teemo')
  await expect(page.locator('.ledger tbody tr')).toHaveCount(win ? 4 : 3)
  await shot(page, '10-perfil')
})

test('não aceitar devolve ao lobby com explicação', async ({ page }) => {
  await reachReadyCheck(page)
  await click(page, 'Recusar')
  await expect(page.getByRole('region', { name: 'Grupo' })).toBeVisible()
  await click(page, 'Procurar partida')
  await expect(found(page)).toBeVisible({ timeout: 10_000 })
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
  await page.getByText('Demonstração', { exact: true }).click()
  await click(page, 'Jogar')
  await click(page, /ARAM/)
  await expect(page.getByRole('alert')).toContainText('bloqueadas')
  await page.getByText('Demonstração', { exact: true }).click()
  await click(page, 'Alternar versão incompatível')
  await expect(page.getByRole('status').filter({ hasText: 'não suportada' })).toHaveCount(0)
  await page.getByText('Demonstração', { exact: true }).click()
  await click(page, /ARAM/)
  await expect(page.getByRole('region', { name: 'Grupo' })).toContainText('ARAM')
})

test('painel social vazio e páginas', async ({ page }) => {
  await page.getByRole('button', { name: /^Amigos/ }).click()
  await expect(page.getByText('Você ainda não tem amigos')).toBeVisible()
  await page.getByRole('textbox', { name: 'Adicionar amigo' }).fill('Ninguém')
  await click(page, 'Adicionar')
  await expect(page.locator('.add-friend .form-error')).toContainText('Não há conta com esse nome')
  await page.getByRole('button', { name: /^Amigos/ }).click()
  await expect(page.locator('.add-friend')).toBeHidden()
  await click(page, 'Coleção')
  await page.getByRole('searchbox').fill('kaisa')
  await expect(page.locator('.grid li')).toHaveCount(1)
  await page.locator('.grid button').click()
  await page.locator('.gallery button').nth(1).click()
  await click(page, 'Início')
  await expect(page.locator('.stage .art')).toHaveAttribute('data-id', /^Kaisa_/)
  await expect(page.locator('main').getByRole('img')).toHaveCount(0)
  await page.getByRole('button', { name: /arte de fundo/ }).click()
  await click(page, 'Abrir Coleção')
  await heading(page, 'Coleção')
  await click(page, 'Início')
  await page.getByRole('button', { name: 'Ajustes' }).hover()
  await expect(page.locator('.rail-item:hover .tip')).toHaveCSS('opacity', '1')
  await click(page, 'Coleção')
  await shot(page, '11-colecao')
  await click(page, 'Loja')
  await heading(page, 'Loja')
  await expect(page.getByText('nenhum dinheiro real')).toBeVisible()
  await shot(page, '13-loja')
  const search = page.getByRole('searchbox', { name: 'Buscar na loja' })
  await search.fill('akali')
  await page.locator('.gallery button').click()
  await shot(page, '14-oferta')
  await click(page, 'Comprar por 1.500 IP')
  await expect(page.getByText('Já está na sua mochila')).toBeVisible()
  await expect(page.getByTestId('ip')).toHaveText('0')
  await click(page, 'Voltar à loja')
  await expect(page.getByText('Nada à venda com esse nome')).toBeVisible()
  // Com o campeão, os visuais dele passam a ser vendidos, só em RP.
  await click(page, 'Visuais')
  await page.locator('.gallery button').first().click()
  await expect(page.getByRole('button', { name: /^Comprar por .* IP/ })).toHaveCount(0)
  await page.getByRole('button', { name: /^Comprar por .* RP/ }).click()
  await expect(page.getByText('Já está na sua mochila')).toBeVisible()
  // As compras e os saldos continuam depois de recarregar e entrar de novo.
  const rp = await page.getByTestId('rp').textContent()
  await page.reload()
  await signIn(page, 'Visitante')
  await home(page)
  await click(page, 'Coleção')
  await expect(page.getByText('Você tem 21 de')).toBeVisible()
  await expect(page.getByText('e 1 visual.')).toBeVisible()
  await click(page, 'Loja')
  await expect(page.getByTestId('rp')).toHaveText(rp!)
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
    // A faixa do topo encosta na borda e termina antes do primeiro jogador.
    const top = (await page.locator('.select-top').boundingBox())!
    const first = (await page.getByRole('list', { name: 'Seu time', exact: true }).locator('li').first().boundingBox())!
    expect(top.y).toBe(0)
    expect(first.y).toBeGreaterThanOrEqual(top.y + top.height)
    await expect(page.getByRole('button', { name: 'Banir Ahri' })).toBeInViewport({ ratio: 1 })
    await expect(page.getByRole('list', { name: 'Adversários', exact: true }).locator('li').last()).toBeInViewport({ ratio: 1 })
    await expect(page.getByRole('list', { name: 'Seu time', exact: true }).locator('li').first()).toBeInViewport({ ratio: 1 })
    expect(await page.locator('.app').evaluate(e => { e.scrollLeft = 500; return e.scrollLeft })).toBe(0)
    await shot(page, `${width}-selecao`)
  })
}

test('duas contas em duas janelas do mesmo mundo', async ({ page }) => {
  const other = await page.context().newPage()
  if (!process.env.SHOTS) await other.route('https://ddragon.leagueoflegends.com/**', route => route.abort())
  await other.goto(page.url())
  await expect(other.getByText('Não use a senha da sua conta Riot')).toBeVisible()
  await shot(other, '20-entrada')
  // A conta da primeira janela não abre na segunda.
  await signIn(other, 'visitante')
  await expect(other.locator('.form-error')).toContainText('já está aberta em outra janela')
  await signIn(other, 'Visitante', 'senha-errada')
  await expect(other.locator('.form-error')).toHaveText('Nome ou senha incorretos.')
  await other.getByRole('button', { name: 'Criar uma conta' }).click()
  await expect(other.getByText('Não há como recuperar a senha')).toBeVisible()
  await shot(other, '21-cadastro')
  await fill(other, 'VISITANTE')
  await click(other, 'Criar e entrar')
  await expect(other.locator('.form-error')).toContainText('já está em uso')
  await fill(other, 'Bia')
  await click(other, 'Criar e entrar')
  await home(other)
  await expect(other.getByRole('button', { name: 'Perfil' })).toContainText('Bia')
  await expect(page.getByRole('button', { name: 'Perfil' })).toContainText('Visitante')

  // Ajuste e grupo de uma não chegam à outra.
  await click(page, 'Ajustes')
  await page.getByLabel('Animações').selectOption('reduced')
  await openLobby(page, /ARAM/)
  await expect(other.locator('html')).toHaveAttribute('data-motion', 'system')
  await home(other)

  // Sair encerra o grupo; entrar de novo, depois de recarregar, traz os ajustes de volta.
  await click(page, 'Fechar grupo')
  await shot(page, '22-ajustes-conta')
  await click(page, 'Sair ou trocar de conta')
  await heading(page, 'Entrar no Limiar')
  await expect(page.locator('html')).toHaveAttribute('data-motion', 'system')
  await page.reload()
  await signIn(page, ' visitante ')
  await home(page)
  await expect(page.locator('html')).toHaveAttribute('data-motion', 'reduced')
  await other.close()
})

test('amizade e conversa entre duas janelas', async ({ page }) => {
  const other = await page.context().newPage()
  if (!process.env.SHOTS) await other.route('https://ddragon.leagueoflegends.com/**', route => route.abort())
  await other.goto(page.url())
  await signUp(other, 'Bia')
  await page.getByRole('button', { name: /^Amigos/ }).click()
  await page.getByRole('textbox', { name: 'Adicionar amigo' }).fill('bia')
  await click(page, 'Adicionar')
  await expect(page.getByText('Pedido enviado')).toBeVisible()
  // O pedido chega sem recarregar, mesmo com o painel fechado.
  await expect(other.getByRole('button', { name: /^Amigos/ })).toContainText('1')
  await other.getByRole('button', { name: /^Amigos/ }).click()
  await click(other, 'Aceitar Visitante')
  await click(page, /Conversar com Bia, Online/)
  await page.getByRole('textbox', { name: 'Mensagem para Bia' }).fill('  bora  ')
  await click(page, 'Enviar')
  await expect(page.locator('.chat ol')).toContainText('bora')
  await expect(other.locator('.social li .badge')).toHaveText('1')
  await click(other, /Conversar com Visitante, Online, 1 não lidas/)
  await expect(other.locator('.chat li').first()).toHaveText('bora')
  await expect(other.locator('.badge')).toHaveCount(0)
  await other.getByRole('textbox', { name: 'Mensagem para Visitante' }).fill('já vou')
  await other.keyboard.press('Enter')
  await expect(page.locator('.chat ol')).toContainText('já vou')
  await shot(page, '00-conversa')
  await openLobby(other, /ARAM/)
  await expect(page.getByRole('button', { name: /Conversar com Bia, Em um grupo/ })).toBeVisible()
  await click(page, 'Desfazer amizade com Bia')
  await click(page, 'Desfazer')
  await expect(page.locator('.chat')).toHaveCount(0)
  await expect(other.getByText('Você ainda não tem amigos')).toBeVisible()
  await other.close()
  await page.getByRole('button', { name: /^Amigos/ }).click()
})

test('excluir a conta pede a senha e volta à entrada', async ({ page }) => {
  await click(page, 'Ajustes')
  await page.getByText('Excluir esta conta').click()
  await page.getByLabel('Sua senha').fill('senha-errada')
  await click(page, 'Excluir para sempre')
  await expect(page.locator('.form-error')).toHaveText('Senha incorreta.')
  await page.getByLabel('Sua senha').fill(PASSWORD)
  await click(page, 'Excluir para sempre')
  await heading(page, 'Entrar no Limiar')
  await signIn(page, 'Visitante')
  await expect(page.locator('.form-error')).toHaveText('Nome ou senha incorretos.')
})
