// Hand-written REST client for the MMO character and zone entry endpoints (`/v1/mmo/*`).
import { apiError } from '../match/email-sign-in';

/** `content/looks.json` keys. */
export interface CharacterLook {
  tunic: string;
  hair: string;
  /** Empty or absent: the first face, the classic cut and no cloak. */
  face?: string;
  hairStyle?: string;
  cloak?: string;
}

export interface CharacterSummary {
  id: string;
  name: string;
  class: string;
  look: CharacterLook;
  realm: number;
  level: number;
  xp: number;
  gold: number;
  worldTier: number;
  zoneKey: string;
  playedSeconds: number;
  createdAt: string;
}

export interface CreateCharacterInput {
  name: string;
  class: string;
  look: CharacterLook;
}

export interface ZoneTicket {
  instanceId: string;
  serverUrl: string;
  /** Base64url; sent in the netcode Hello (ticket v2). */
  ticket: string;
  ticketExpiresAt: string;
  zone: {
    key: string;
    channel: number;
    name: string;
  };
  epoch: number;
}

export class MmoApi {
  constructor(
    private readonly base: string,
    private token: string,
    private readonly renew?: () => Promise<string>,
  ) {}

  private send(method: string, path: string, body?: unknown, signal?: AbortSignal): Promise<Response> {
    return fetch(`${this.base}${path}`, {
      method,
      signal,
      headers: {
        Authorization: `Bearer ${this.token}`,
        ...(body === undefined ? {} : { 'Content-Type': 'application/json' }),
      },
      body: body === undefined ? undefined : JSON.stringify(body),
    });
  }

  /** One authorised request; null for a 204. Renews the access token once on a 401. */
  async call<T>(method: string, path: string, body?: unknown, signal?: AbortSignal): Promise<T | null> {
    let res = await this.send(method, path, body, signal);
    if (res.status === 401 && this.renew) {
      this.token = await this.renew();
      res = await this.send(method, path, body, signal);
    }
    if (!res.ok) throw await apiError(res, 'mmo');
    return res.status === 204 ? null : ((await res.json()) as T);
  }

  async listCharacters(signal?: AbortSignal): Promise<CharacterSummary[]> {
    const res = await this.call<{ characters: CharacterSummary[] }>('GET', '/mmo/characters', undefined, signal);
    return res?.characters ?? [];
  }

  async checkName(name: string, signal?: AbortSignal): Promise<{ name: string; available: boolean }> {
    const res = await this.call<{ name: string; available: boolean }>(
      'GET',
      `/mmo/character-names/${encodeURIComponent(name)}`,
      undefined,
      signal,
    );
    return res as { name: string; available: boolean };
  }

  async createCharacter(input: CreateCharacterInput): Promise<CharacterSummary> {
    const res = await this.call<CharacterSummary>('POST', '/mmo/characters', input);
    return res as CharacterSummary;
  }

  async deleteCharacter(id: string): Promise<void> {
    await this.call('DELETE', `/mmo/characters/${encodeURIComponent(id)}`);
  }

  async enterZone(characterId: string, region?: string, skipInstance?: string): Promise<ZoneTicket> {
    const body: { characterId: string; region?: string; skipInstance?: string } = { characterId };
    if (region) body.region = region;
    if (skipInstance) body.skipInstance = skipInstance;
    const res = await this.call<ZoneTicket>('POST', '/mmo/enter', body);
    return res as ZoneTicket;
  }
}
