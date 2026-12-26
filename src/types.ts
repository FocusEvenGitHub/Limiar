// Espelho dos tipos de `crates/client`. Os testes de ponta a ponta usam o núcleo real e acusam divergências.
export type Mode = 'draft' | 'rankedSolo' | 'rankedFlex' | 'aram' | 'practice' | 'bots' | 'custom'
export type Level = 'easy' | 'medium' | 'hard'
export type LobbySeat = { kind: 'empty' } | { kind: 'person'; id: string } | { kind: 'bot'; level: Level }
export type Role = 'top' | 'jungle' | 'mid' | 'bottom' | 'support' | 'fill'
export type Presence = 'online' | 'inParty' | 'inGame' | 'offline'

export interface Member { id: string; name: string; me: boolean; leader: boolean; roles: [Role, Role] }
export interface Lobby { mode: Mode; modeLabel: string; limit: number; members: Member[]; invited: string[]; level: Level | null; seats: LobbySeat[]; bans: boolean; notice: string | null }
export interface Queue { modeLabel: string; startedAt: number; estimateSecs: number; members: Member[]; limit: number; notice: string | null }
export interface ReadyCheck { modeLabel: string; startedAt: number; endsAt: number; accepted: boolean; ready: number }
export interface Invite { party: string; from: string; modeLabel: string; endsAt: number }
export interface Slot { name: string; role: Role; champion: string | null; hover: string | null; skin: number; empty: boolean }
export interface ChampionSelect {
  step: 'ban' | 'pick' | 'final'
  startedAt: number
  endsAt: number
  slots: Slot[]
  me: number
  active: number | null
  bans: (string | null)[]
  myBan: string | null
  banning: boolean
  free: boolean
  spells: [string, string]
  runePage: string
  runePages: string[]
  chat: string
}
export interface Player { name: string; champion: string; skin: number; ally: boolean; me: boolean; spells: string[]; runePage: string }
export interface Match { startedAt: number; endsAt: number; mode: string; chat: string; players: Player[] }
export interface PlayerResult extends Player { kills: number; deaths: number; assists: number; damage: number; gold: number; cs: number }
export interface Reward { ip: number; rp: number; xp: number; levelUp: number | null }
export interface MatchResult { id: string; playedAt: number; durationSecs: number; mode: string; win: boolean; players: PlayerResult[]; reward: Reward | null; ranking: { change: number; tier: string; points: number } | null; honor: Honor | null }
export type HonorKind = 'calm' | 'teamwork' | 'leadership'
/** `player` é a posição em `MatchResult.players`. */
export interface Honor { player: number; kind: HonorKind }

export type Phase =
  | { name: 'home' }
  | ({ name: 'lobby' } & Lobby)
  | ({ name: 'matchmaking' } & Queue)
  | ({ name: 'readyCheck' } & ReadyCheck)
  | ({ name: 'championSelect' } & ChampionSelect)
  | ({ name: 'loading' } & Match)
  | ({ name: 'postGame' } & MatchResult)

export interface Friend { id: string; name: string; relation: 'friend' | 'incoming' | 'outgoing'; presence: Presence; unread: number }
export interface Message { id: number; friendId: string; mine: boolean; sender: string | null; text: string; sentAt: number }
export interface Account { id: number; name: string }
export interface View {
  account: Account | null
  unsaved: boolean
  connection: 'connecting' | 'connected' | 'reconnecting' | 'incompatible'
  phase: Phase
  friends: Friend[]
  invites: Invite[]
  chat: string | null
  messages: Message[]
  diagnostics: { applied: number; stale: number; unknown: number; resyncs: number }
}

export interface Settings { motion: 'system' | 'reduced' | 'full'; fullscreen: boolean; socialOpen: boolean; matchAlert: boolean; backdrop: string }
export interface Champion { id: string; name: string; title: string; tags: string[]; skins: { num: number; name: string }[] }
export interface Catalog { version: string; champions: Champion[]; spells: { id: string; name: string }[] }
export interface Profile { name: string; level: number; xpInLevel: number; xpToNext: number; queues: { queue: string; tier: string | null; points: number; wins: number; losses: number }[]; honors: Record<HonorKind, number> }
export interface Collection { champions: string[]; skins: string[] }
export type Currency = 'ip' | 'rp'
export interface Offer { champion: string; skin: number; ip: number | null; rp: number }
export interface Entry { kind: Currency; amount: number; reason: 'start' | 'match' | 'level' | 'purchase'; ref: string; createdAt: number }
export interface Wallet { ip: number; rp: number; entries: Entry[] }
export interface Tournament { name: string; day: string; startsAt: number }
export interface News { kind: string; title: string; text: string; page: 'clash' | 'collection' | null }

export type Command =
  | { type: 'createLobby'; mode: Mode }
  | { type: 'kick'; member: string }
  | { type: 'invite'; friend: string }
  | { type: 'answerInvite'; party: string; accept: boolean }
  | { type: 'setRoles'; roles: [Role, Role] }
  | { type: 'takeSeat'; seat: number }
  | { type: 'setBot'; seat: number; level: Level | null }
  | { type: 'setLevel'; level: Level }
  | { type: 'setBans'; on: boolean }
  | { type: 'honor'; honor: Honor }
  | { type: 'hover' | 'ban' | 'pick'; champion: string }
  | { type: 'setSpells'; spells: [string, string] }
  | { type: 'setRunes'; page: string }
  | { type: 'setSkin'; skin: number }
  | { type: 'buy'; champion: string; skin: number; currency: Currency }
  | { type: 'sendMessage'; friend: string; text: string }
  | { type: 'requestFriend'; name: string }
  | { type: 'answerFriend'; friend: string; accept: boolean }
  | { type: 'removeFriend'; friend: string }
  | { type: 'openChat'; friend: string | null }
  | { type: 'leaveLobby' | 'startQueue' | 'cancelQueue' | 'acceptMatch' | 'declineMatch' | 'returnHome' | 'playAgain' }

export type Fault = 'disconnect' | 'outOfOrder' | 'duplicate' | 'unknownEvent' | 'toggleVersion'
