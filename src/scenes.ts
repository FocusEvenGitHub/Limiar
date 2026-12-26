import portal from './assets/scenes/portal.webp'
import arena from './assets/scenes/arena.webp'
import relicario from './assets/scenes/relicario.webp'
import vale from './assets/scenes/vale.webp'
import portalCard from './assets/scenes/portal-card.webp'
import arenaCard from './assets/scenes/arena-card.webp'
import relicarioCard from './assets/scenes/relicario-card.webp'
import type { News } from './types'

/** Ilustrações originais, geradas por `scripts/scenes.sh`. */
export const VALLEY = vale
const PORTAL = { wide: portal, card: portalCard }
const BY_PAGE = { clash: { wide: arena, card: arenaCard }, collection: { wide: relicario, card: relicarioCard } }
export const scene = (page?: News['page']) => (page ? BY_PAGE[page] : PORTAL)
