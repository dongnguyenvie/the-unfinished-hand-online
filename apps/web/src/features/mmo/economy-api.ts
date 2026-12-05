// Hand-written REST client for the read-only economy endpoints: the market and the mail list (mmo.md §13.7, P21).
// Buying, listing, cancelling and claiming happen in the zone, through the wire (`Economy`).
import { t, type MessageKey } from '../../shared/i18n';
import { ApiError, errorLine } from './api-error';
import type { MmoApi } from './mmo-api';

export interface ItemView {
  uid: string;
  base: string;
  rarity: number;
  ilvl: number;
  quality: number;
  affixes: { id: string; roll: number; greater: boolean }[];
  aspect: string | null;
  uniqueId: string | null;
  setId: string | null;
  class: string | null;
  sockets: (string | null)[];
  upgrade: number;
  durability: number;
  durabilityMax: number;
  /** A unique's power roll, null for the default one. */
  powerRoll: number | null;
}

export interface ListingView {
  id: string;
  seller: string;
  price: number;
  power: number;
  slotKind: number;
  item: ItemView;
  expiresAt: string;
}

export interface MailView {
  id: string;
  kind: string;
  gold: number;
  items: ItemView[];
  reference: string | null;
  expiresAt: string | null;
}

export interface MarketFilter {
  rarity?: number;
  sort?: 'new' | 'price_asc' | 'price_desc' | 'power';
}

export class EconomyApi {
  constructor(
    private readonly api: MmoApi,
    private readonly realm: () => number,
  ) {}

  async market(filter: MarketFilter = {}): Promise<ListingView[]> {
    const q = new URLSearchParams({ realm: String(this.realm()), limit: '100' });
    if (filter.rarity !== undefined) q.set('rarity', String(filter.rarity));
    if (filter.sort) q.set('sort', filter.sort);
    const res = await this.api.call<{ listings: ListingView[] }>('GET', `/mmo/market?${q.toString()}`);
    return res?.listings ?? [];
  }

  async mail(characterId: string): Promise<MailView[]> {
    const res = await this.api.call<{ mail: MailView[] }>(
      'GET',
      `/mmo/characters/${encodeURIComponent(characterId)}/mail`,
    );
    return res?.mail ?? [];
  }
}

const CODES: readonly (readonly [string, MessageKey])[] = [
  ['INVALID_REALM', 'economy.error.realm'],
  ['VALIDATION', 'economy.error.filter'],
];

export function economyErrorLine(e: unknown): string {
  const refusal = e instanceof ApiError ? e.code : undefined;
  const hit = CODES.find(([code]) => code === refusal);
  return hit ? t(hit[1]) : errorLine(e);
}
