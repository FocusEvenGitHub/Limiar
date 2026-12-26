// Espelho dos tipos de `crates/client`. Os testes de ponta a ponta usam o núcleo real e acusam divergências.
export type Mode = 'draft' | 'rankedSolo' | 'rankedFlex' | 'aram'
export type Role = 'top' | 'jungle' | 'mid' | 'bottom' | 'support' | 'fill'
export type Presence = 'online' | 'away' | 'inGame' | 'offline'

export interface Member { id: string; name: string; me: boolean }
export interface Lobby { mode: Mode; modeLabel: string; limit: number; members: Member[]; roles: [Role, Role]; notice: string | null }
export interface Queue { modeLabel: string; startedAt: number; estimateSecs: number; members: Member[]; limit: number }
export interface ReadyCheck { modeLabel: string; startedAt: number; endsAt: number; accepted: boolean }
export interface Slot { name: string; role: Role; champion: string | null; skin: number }
export interface ChampionSelect {
  step: 'ban' | 'pick' | 'final'
  startedAt: number
  endsAt: number
  slots: Slot[]
  me: number
  turn: number
  active: number | null
  bans: (string | null)[]
  myBan: string | null
  hover: string | null
  spells: [string, string]
  runePage: string
  runePages: string[]
  chat: string
}
export interface Player { name: string; champion: string; skin: number; ally: boolean; me: boolean }
export interface Match { startedAt: number; endsAt: number | null; mode: string; chat: string; players: Player[] }
export interface PlayerResult extends Player { kills: number; deaths: number; assists: number; damage: number; gold: number; cs: number }
export interface MatchResult { id: string; playedAt: number; durationSecs: number; mode: string; win: boolean; players: PlayerResult[] }

export type Phase =
  | { name: 'home' }
  | ({ name: 'lobby' } & Lobby)
  | ({ name: 'matchmaking' } & Queue)
  | ({ name: 'readyCheck' } & ReadyCheck)
  | ({ name: 'championSelect' } & ChampionSelect)
  | ({ name: 'loading' | 'inGame' } & Match)
  | ({ name: 'postGame' } & MatchResult)

export interface Friend { id: string; name: string; presence: Presence }
export interface Message { id: number; friendId: string; mine: boolean; text: string; sentAt: number }
export interface View {
  connection: 'connecting' | 'connected' | 'reconnecting' | 'incompatible'
  phase: Phase
  friends: Friend[]
  messages: Message[]
  diagnostics: { applied: number; stale: number; unknown: number; resyncs: number }
}

export interface Settings { motion: 'system' | 'reduced' | 'full'; fullscreen: boolean; socialOpen: boolean; matchAlert: boolean; backdrop: string }
export interface Champion { id: string; name: string; title: string; tags: string[]; skins: { num: number; name: string }[] }
export interface Catalog { version: string; champions: Champion[]; spells: { id: string; name: string }[] }
export interface Profile { name: string; tag: string; level: number; progress: number; queues: { queue: string; tier: string; points: number; wins: number; losses: number }[] }
export interface Collection { champions: string[]; skins: string[]; loot: { name: string; kind: string; count: number }[] }
export interface Offer { champion: string; skin: number; essence: number | null; rp: number; owned: boolean }
export interface Store { essence: number; rp: number; offers: Offer[] }
export interface Tournament { name: string; day: string; startsAt: number }
export interface News { kind: string; title: string; text: string; page: 'clash' | 'collection' | null }
export interface Capability { name: string; status: 'simulated' | 'readOnlyDemo' | 'unsupported'; note: string }

export type Command =
  | { type: 'createLobby'; mode: Mode }
  | { type: 'invite'; friend: string }
  | { type: 'kick'; member: string }
  | { type: 'setRoles'; roles: [Role, Role] }
  | { type: 'hover' | 'ban' | 'pick'; champion: string }
  | { type: 'setSpells'; spells: [string, string] }
  | { type: 'setRunes'; page: string }
  | { type: 'setSkin'; skin: number }
  | { type: 'buyDemo'; champion: string; skin: number; currency: 'essence' | 'rp' }
  | { type: 'sendMessage'; friend: string; text: string }
  | { type: 'leaveLobby' | 'startQueue' | 'cancelQueue' | 'acceptMatch' | 'declineMatch' | 'endDemoMatch' | 'returnHome' | 'playAgain' }

export type Fault = 'disconnect' | 'outOfOrder' | 'duplicate' | 'unknownEvent' | 'toggleVersion'
