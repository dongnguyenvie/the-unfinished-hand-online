// MMO authentication and session management via rb_mod_auth & rb_mod_users.
// Uses Email OTP (request + verify), refresh token persistence, and optional Google/Apple when configured.
import { apiError } from '../match/email-sign-in';
import type { Lang } from '../../shared/i18n';

const ACCESS_KEY = 'mmo.accessToken';
const REFRESH_KEY = 'mmo.refreshToken';
const EMAIL_KEY = 'mmo.email';
const DEVICE_KEY = 'mmo.deviceId';
const USER_KEY = 'mmo.userId';

export interface OtpChallenge {
  challengeId: string;
  resendAvailableAt: string;
}

export interface MeAccount {
  id: string;
  email: string | null;
  locale: string;
}

interface SessionBody {
  session: { accessToken: string; refreshToken: string };
}

interface LegalDocBody {
  document: { version: string } | null;
}

function lsGet(key: string): string | null {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}

function lsSet(key: string, val: string | null): void {
  try {
    if (val === null) localStorage.removeItem(key);
    else localStorage.setItem(key, val);
  } catch {
    // Private mode
  }
}

function uuid(): string {
  if (typeof crypto.randomUUID === 'function') return crypto.randomUUID();
  const b = crypto.getRandomValues(new Uint8Array(16));
  b[6] = ((b[6] ?? 0) & 0x0f) | 0x40;
  b[8] = ((b[8] ?? 0) & 0x3f) | 0x80;
  const h = Array.from(b, (x) => x.toString(16).padStart(2, '0')).join('');
  return `${h.slice(0, 8)}-${h.slice(8, 12)}-${h.slice(12, 16)}-${h.slice(16, 20)}-${h.slice(20)}`;
}

export function getDeviceId(): string {
  let id = lsGet(DEVICE_KEY);
  if (!id) {
    id = uuid();
    lsSet(DEVICE_KEY, id);
  }
  return id;
}

export const googleConfigured = (): boolean => Boolean(import.meta.env.VITE_GOOGLE_CLIENT_ID);
export const appleConfigured = (): boolean => Boolean(import.meta.env.VITE_APPLE_CLIENT_ID);

export class MmoAuth {
  private access = lsGet(ACCESS_KEY) ?? '';
  private refresh = lsGet(REFRESH_KEY) ?? '';
  private userId = lsGet(USER_KEY) ?? '';
  private inflightRefresh: Promise<string> | null = null;

  constructor(private readonly base: string) {}

  get token(): string {
    return this.access;
  }

  get hasRefresh(): boolean {
    return Boolean(this.refresh);
  }

  get currentUserId(): string {
    return this.userId;
  }

  get savedEmail(): string {
    return lsGet(EMAIL_KEY) ?? '';
  }

  private saveSession(access: string, refresh: string, email?: string): void {
    this.access = access;
    this.refresh = refresh;
    lsSet(ACCESS_KEY, access);
    lsSet(REFRESH_KEY, refresh);
    if (email !== undefined) lsSet(EMAIL_KEY, email);
  }

  clear(): void {
    this.access = '';
    this.refresh = '';
    this.userId = '';
    lsSet(ACCESS_KEY, null);
    lsSet(REFRESH_KEY, null);
    lsSet(USER_KEY, null);
  }

  async requestEmailOtp(email: string, locale: Lang): Promise<OtpChallenge> {
    const res = await fetch(`${this.base}/auth/email-otp`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ email, locale }),
    });
    if (!res.ok) throw await apiError(res, 'signIn');
    const body = (await res.json()) as { challenge: OtpChallenge };
    lsSet(EMAIL_KEY, email);
    return body.challenge;
  }

  private async fetchLegalVersions(): Promise<{ termsVersion: string; privacyVersion: string } | null> {
    const [termsRes, privacyRes] = await Promise.all([
      fetch(`${this.base}/legal-documents/TERMS`),
      fetch(`${this.base}/legal-documents/PRIVACY`),
    ]);
    if (!termsRes.ok || !privacyRes.ok) return null;
    const tDoc = ((await termsRes.json()) as LegalDocBody).document;
    const pDoc = ((await privacyRes.json()) as LegalDocBody).document;
    if (!tDoc || !pDoc) return null;
    return { termsVersion: tDoc.version, privacyVersion: pDoc.version };
  }

  async verifyEmailOtp(challengeId: string, code: string, email: string): Promise<MeAccount> {
    const device = { deviceId: getDeviceId(), platform: 'WEB' };
    const consent = await this.fetchLegalVersions();
    const res = await fetch(`${this.base}/auth/email-otp/verify`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(consent ? { challengeId, code, consent, device } : { challengeId, code, device }),
    });
    if (!res.ok) throw await apiError(res, 'signIn');
    const { session } = (await res.json()) as SessionBody;
    this.saveSession(session.accessToken, session.refreshToken, email);
    return this.getMe();
  }

  async refreshSession(): Promise<string> {
    if (this.inflightRefresh) return this.inflightRefresh;
    this.inflightRefresh = (async () => {
      if (!this.refresh) throw new Error('missing refresh token');
      const res = await fetch(`${this.base}/auth/sessions/refresh`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ refreshToken: this.refresh, deviceId: getDeviceId() }),
      });
      if (!res.ok) {
        this.clear();
        throw await apiError(res, 'signIn');
      }
      const { session } = (await res.json()) as SessionBody;
      this.saveSession(session.accessToken, session.refreshToken);
      return session.accessToken;
    })().finally(() => {
      this.inflightRefresh = null;
    });
    return this.inflightRefresh;
  }

  async restoreSession(): Promise<MeAccount | null> {
    if (!this.access && !this.refresh) return null;
    try {
      if (!this.access && this.refresh) await this.refreshSession();
      return await this.getMe();
    } catch {
      if (this.refresh) {
        try {
          await this.refreshSession();
          return await this.getMe();
        } catch {
          this.clear();
          return null;
        }
      }
      this.clear();
      return null;
    }
  }

  async getMe(): Promise<MeAccount> {
    let res = await fetch(`${this.base}/me`, {
      headers: { Authorization: `Bearer ${this.access}` },
    });
    if (res.status === 401 && this.refresh) {
      await this.refreshSession();
      res = await fetch(`${this.base}/me`, {
        headers: { Authorization: `Bearer ${this.access}` },
      });
    }
    if (!res.ok) throw await apiError(res, 'signIn');
    const { me } = (await res.json()) as { me: MeAccount };
    this.userId = me.id;
    lsSet(USER_KEY, me.id);
    if (me.email) lsSet(EMAIL_KEY, me.email);
    return me;
  }

  async updateLocale(locale: Lang): Promise<void> {
    if (!this.access) return;
    let res = await fetch(`${this.base}/me/locale`, {
      method: 'PUT',
      headers: { Authorization: `Bearer ${this.access}`, 'Content-Type': 'application/json' },
      body: JSON.stringify({ locale }),
    });
    if (res.status === 401 && this.refresh) {
      await this.refreshSession();
      res = await fetch(`${this.base}/me/locale`, {
        method: 'PUT',
        headers: { Authorization: `Bearer ${this.access}`, 'Content-Type': 'application/json' },
        body: JSON.stringify({ locale }),
      });
    }
    if (!res.ok) throw await apiError(res, 'mmo');
  }

  async signOut(): Promise<void> {
    const tok = this.access;
    this.clear();
    if (!tok) return;
    try {
      await fetch(`${this.base}/auth/sign-out`, {
        method: 'POST',
        headers: { Authorization: `Bearer ${tok}` },
      });
    } catch {
      // Best effort
    }
  }
}
