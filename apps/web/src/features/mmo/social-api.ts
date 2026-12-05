// Hand-written REST client for the social endpoints (`/v1/mmo/*`, mmo.md §11).
import { t, type MessageKey } from '../../shared/i18n';
import { ApiError, errorLine } from './api-error';
import type { MmoApi } from './mmo-api';

export interface SocialMember {
  characterId: string;
  name: string;
  level: number;
  online: boolean;
  slot: number;
  /** The class key (`warden`, ...); absent from an older API. */
  class?: string;
  /** The zone of the member's last save; absent from an older API. */
  zoneKey?: string;
}

export interface SocialParty {
  id: string;
  leader: string;
  members: SocialMember[];
}

export interface SocialGuild {
  id: string;
  name: string;
  tag: string;
  house: string | null;
  leader: string;
  memberCount: number;
}

export interface SocialInvite {
  id: string;
  kind: 'party' | 'guild';
  fromName: string;
  guildName: string | null;
  expiresAt: string;
}

/** A waiting friend request (mmo.md §11.8); `characterId`, `name`, `level` are the other side. */
export interface FriendRequest {
  id: string;
  characterId: string;
  name: string;
  level: number;
  createdAt: string;
}

export interface SocialOverview {
  party: SocialParty | null;
  guild: SocialGuild | null;
  invites: SocialInvite[];
  /** Mail with something still to claim. */
  mail: number;
  /** Friend requests waiting on us. */
  friendRequests: FriendRequest[];
  /** Friend requests we sent that still wait. */
  friendRequestsSent: FriendRequest[];
}

/** One friend (`characterFriends`, mmo.md §11.8). */
export interface Friend {
  characterId: string;
  name: string;
  level: number;
  /** The class key (`warden`, ...). */
  class: string;
  /** The zone of their last save: where they are when online. */
  zoneKey: string;
  online: boolean;
  since: string;
}

export interface FriendList {
  /** Online first, then by name. */
  friends: Friend[];
  incoming: FriendRequest[];
  outgoing: FriendRequest[];
}

export interface CharacterHouse {
  house: string;
  reputation: number;
  tier: string;
  points: number;
  canChangeThisSeason: boolean;
}

export interface HouseStanding {
  house: string;
  points: number;
  members: number;
}

/** One kept public chat line (`GET /mmo/characters/{id}/chat-history`, mmo.md §11.1). */
export interface ChatHistoryLine {
  /** The bus channel name: `zone`, `party`, `raid`, `guild` or `world`. */
  channel: string;
  fromCharacter: string;
  from: string;
  guildTag: string;
  text: string;
  /** When it was said, Unix milliseconds. */
  unixMs: number;
}

/** One other hero online (`listOnline`, mmo.md §11.6). */
export interface OnlinePlayer {
  characterId: string;
  name: string;
  /** The class key (`warden`, ...). */
  class: string;
  level: number;
  zoneKey: string;
  /** In our zone instance: then `x`, `z` are where they were a few seconds ago. */
  sameZone: boolean;
  x?: number;
  z?: number;
  party: boolean;
  guild: boolean;
  guildTag: string;
}

export interface OnlineList {
  /** Our own zone. */
  zoneKey: string;
  /** Our zone instance first, then the same zone, then by name. */
  players: OnlinePlayer[];
}

export interface CharacterRef {
  characterId: string;
  name: string;
}

const seg = encodeURIComponent;

export class SocialApi {
  constructor(private readonly api: MmoApi) {}

  private async get<T>(path: string): Promise<T> {
    return (await this.api.call<T>('GET', path)) as T;
  }

  private async post<T = unknown>(path: string, body?: unknown): Promise<T> {
    return (await this.api.call<T>('POST', path, body)) as T;
  }

  friends(characterId: string): Promise<FriendList> {
    return this.get(`/mmo/characters/${seg(characterId)}/friends`);
  }

  /** Asks `name` to be friends; `friends` when they had asked first (we are friends now). */
  async sendFriendRequest(characterId: string, name: string): Promise<{ friends: boolean }> {
    const body = await this.post<{ requestId: string | null; friends: boolean }>(
      `/mmo/characters/${seg(characterId)}/friends/requests`,
      { characterName: name },
    );
    return { friends: body.friends };
  }

  async answerFriendRequest(id: string, answer: 'accept' | 'decline' | 'cancel'): Promise<void> {
    await this.post(`/mmo/friends/requests/${seg(id)}/${answer}`);
  }

  async removeFriend(characterId: string, friendId: string): Promise<void> {
    await this.api.call('DELETE', `/mmo/characters/${seg(characterId)}/friends/${seg(friendId)}`);
  }

  overview(characterId: string): Promise<SocialOverview> {
    return this.get(`/mmo/characters/${seg(characterId)}/social`);
  }

  /** The kept lines of World, `zoneKey`'s zone chat, the party and the guild, oldest first. */
  async chatHistory(characterId: string, zoneKey: string): Promise<ChatHistoryLine[]> {
    const q = zoneKey ? `?zoneKey=${encodeURIComponent(zoneKey)}` : '';
    const body = await this.get<{ lines: ChatHistoryLine[] }>(`/mmo/characters/${seg(characterId)}/chat-history${q}`);
    return body.lines;
  }

  online(characterId: string): Promise<OnlineList> {
    return this.get(`/mmo/characters/${seg(characterId)}/online`);
  }

  lookup(name: string): Promise<CharacterRef> {
    return this.get(`/mmo/social/lookup/${seg(name)}`);
  }

  createParty(characterId: string): Promise<{ id: string }> {
    return this.post('/mmo/parties', { characterId });
  }

  async inviteToParty(partyId: string, characterId: string, characterName: string): Promise<void> {
    await this.post(`/mmo/parties/${seg(partyId)}/invites`, { characterId, characterName });
  }

  async leaveParty(partyId: string, characterId: string): Promise<void> {
    await this.post(`/mmo/parties/${seg(partyId)}/leave`, { characterId });
  }

  async kickFromParty(partyId: string, characterId: string, targetCharacterId: string): Promise<void> {
    await this.post(`/mmo/parties/${seg(partyId)}/kick`, { characterId, targetCharacterId });
  }

  async createGuild(characterId: string, name: string, tag: string): Promise<void> {
    await this.post('/mmo/guilds', { characterId, name, tag });
  }

  async inviteToGuild(guildId: string, characterId: string, characterName: string): Promise<void> {
    await this.post(`/mmo/guilds/${seg(guildId)}/invites`, { characterId, characterName });
  }

  async leaveGuild(guildId: string, characterId: string): Promise<void> {
    await this.post(`/mmo/guilds/${seg(guildId)}/leave`, { characterId });
  }

  async acceptInvite(invite: SocialInvite): Promise<void> {
    const kind = invite.kind === 'party' ? 'parties' : 'guilds';
    await this.post(`/mmo/${kind}/invites/${seg(invite.id)}/accept`);
  }

  async declineInvite(invite: SocialInvite): Promise<void> {
    const kind = invite.kind === 'party' ? 'parties' : 'guilds';
    await this.post(`/mmo/${kind}/invites/${seg(invite.id)}/decline`);
  }

  /** The character's house, or null before the sorting. */
  async house(characterId: string): Promise<CharacterHouse | null> {
    try {
      return await this.get<CharacterHouse>(`/mmo/characters/${seg(characterId)}/house`);
    } catch (e) {
      if (e instanceof ApiError && e.code === 'HOUSE_MISMATCH') return null;
      throw e;
    }
  }

  async houseCup(): Promise<HouseStanding[]> {
    return (await this.get<{ standings: HouseStanding[] }>('/mmo/houses/cup')).standings;
  }

  async joinHouse(op: 'sort' | 'change', characterId: string, house: string): Promise<void> {
    await this.post(`/mmo/houses/${op}`, { characterId, house });
  }
}

/** The API's refusal codes the social UI words itself; others show the API's line. */
const CODES: readonly (readonly [string, MessageKey])[] = [
  ['ALREADY_IN_PARTY', 'social.error.inParty'],
  ['PARTY_FULL', 'social.error.partyFull'],
  ['INVITE_EXPIRED', 'social.error.inviteExpired'],
  ['ALREADY_IN_GUILD', 'social.error.inGuild'],
  ['INVALID_GUILD_NAME', 'social.error.guildName'],
  ['GUILD_NAME_TAKEN', 'social.error.guildNameTaken'],
  ['INVALID_GUILD_TAG', 'social.error.guildTag'],
  ['HOUSE_LEVEL_TOO_LOW', 'social.error.houseLevel'],
  ['HOUSE_CHANGE_COOLDOWN', 'social.error.houseCooldown'],
  ['INSUFFICIENT_GOLD', 'social.error.gold'],
  ['CHARACTER_ONLINE', 'social.error.online'],
  ['ALREADY_FRIENDS', 'social.error.alreadyFriends'],
  ['FRIEND_LIMIT', 'social.error.friendLimit'],
  ['FRIEND_REQUESTS_FULL', 'social.error.friendRequestsFull'],
  ['FRIEND_REQUEST_PENDING', 'social.error.friendPending'],
  ['REALM_MISMATCH', 'social.error.realm'],
];

export function socialErrorLine(e: unknown): string {
  const refusal = e instanceof ApiError ? e.code : undefined;
  const hit = CODES.find(([code]) => code === refusal);
  return hit ? t(hit[1]) : errorLine(e);
}
