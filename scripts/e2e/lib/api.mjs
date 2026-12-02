// The REST side of a run: accounts through the real e-mail OTP (the code comes from `/debug/otp`, not an inbox),
// characters, zone entry, and the debug kit's `/debug/*` routes. Plain `fetch`, no browser.

export class ApiError extends Error {
  constructor(method, url, status, body) {
    super(`${method} ${url} -> ${status} ${typeof body === 'string' ? body : JSON.stringify(body)}`);
    this.status = status;
    this.body = body;
  }
}

async function call(method, url, { token, body, ip } = {}) {
  const res = await fetch(url, {
    method,
    headers: {
      ...(body ? { 'Content-Type': 'application/json' } : {}),
      ...(token ? { Authorization: `Bearer ${token}` } : {}),
      ...(ip ? { 'X-Forwarded-For': ip } : {}),
    },
    body: body ? JSON.stringify(body) : undefined,
  });
  const text = await res.text();
  let json;
  try {
    json = text ? JSON.parse(text) : undefined;
  } catch {
    json = text;
  }
  if (!res.ok) throw new ApiError(method, url, res.status, json);
  return json;
}

// Each account signs in from its own client address (`X-Forwarded-For`, read as the one hop the stack trusts): the
// public sign-in limit is 10 per address per 10 min, and a run signs in more accounts than that.
let addresses = 0;
const nextAddress = () => {
  addresses += 1;
  return `10.0.${(addresses >> 8) & 255}.${addresses & 255}`;
};

/**
 * A position in a debug op is whole world units on the wire: the game server refuses a fraction (`expected i32`, logged
 * as "does not decode" and silent for the flow, which then waits out its own timeout). A probe's position is a
 * fraction, so the kit rounds `x` and `z` here, for every flow.
 */
export function wholeUnits(fields) {
  if (!fields || typeof fields !== 'object') return fields;
  const out = { ...fields };
  for (const k of ['x', 'z']) if (typeof out[k] === 'number') out[k] = Math.round(out[k]);
  return out;
}

/** The debug routes (loopback only). `root` is the API origin without `/v1`. */
export class Debug {
  constructor(root) {
    this.root = root;
  }
  ping = () => call('GET', `${this.root}/debug/ping`);
  otp = (email) => call('GET', `${this.root}/debug/otp?email=${encodeURIComponent(email)}`);
  /** Lifts the one-code-a-minute resend cooldown of an address (the kit's own route; the API's rule is untouched). */
  otpCooldown = (email) => call('POST', `${this.root}/debug/otp/cooldown`, { body: { email } });
  characters = (email) => call('GET', `${this.root}/debug/characters?email=${encodeURIComponent(email)}`);
  /** One op (`{op:'setLevel', level:30}`) or several. */
  ops = (id, ops) =>
    call('POST', `${this.root}/debug/characters/${id}/ops`, {
      body: Array.isArray(ops) ? { ops: ops.map(wholeUnits) } : wholeUnits(ops),
    });
  op = (id, name, fields = {}) =>
    call('POST', `${this.root}/debug/characters/${id}/op/${name}`, { body: wholeUnits(fields) });
  preset = (id, name) => call('POST', `${this.root}/debug/characters/${id}/preset/${name}`, { body: {} });
  /** Opens a locked class (`cyborg`) to the account, while the API process runs. */
  unlock = (email, cls) => call('POST', `${this.root}/debug/unlock`, { body: { email, class: cls } });
}

export class Account {
  /** @param {string} base `http://host:port/v1` */
  constructor(base, email, locale = 'en') {
    this.base = base;
    this.email = email;
    this.locale = locale;
    this.access = '';
    this.refresh = '';
    this.userId = '';
    this.deviceId = crypto.randomUUID();
  }

  /** Signs in through the OTP flow the web client uses, the code read by `debug.otp`. */
  async signIn(debug) {
    const ip = nextAddress();
    const { challenge } = await call('POST', `${this.base}/auth/email-otp`, {
      body: { email: this.email, locale: this.locale },
      ip,
    });
    const { code } = await debug.otp(this.email);
    let consent;
    try {
      const [t, p] = await Promise.all(
        ['TERMS', 'PRIVACY'].map((k) => call('GET', `${this.base}/legal-documents/${k}`)),
      );
      if (t.document && p.document) consent = { termsVersion: t.document.version, privacyVersion: p.document.version };
    } catch {
      /* no legal documents: no consent */
    }
    const device = { deviceId: this.deviceId, platform: 'WEB' };
    const { session } = await call('POST', `${this.base}/auth/email-otp/verify`, {
      body: { challengeId: challenge.challengeId, code, ...(consent ? { consent } : {}), device },
      ip,
    });
    this.access = session.accessToken;
    this.refresh = session.refreshToken;
    this.userId = (await this.me()).id;
    return this;
  }

  me = async () => (await call('GET', `${this.base}/me`, { token: this.access })).me;
  characters = async () => (await call('GET', `${this.base}/mmo/characters`, { token: this.access })).characters ?? [];
  /** `{name, class, look}`; the look defaults to the first tunic and hair. */
  async createCharacter({ name, cls = 'warden', tunic = 'tunic_brick', hair = 'hair_ink' }) {
    const r = await call('POST', `${this.base}/mmo/characters`, {
      token: this.access,
      body: { name, class: cls, look: { tunic, hair } },
    });
    return r.character ?? r;
  }
  enter = (characterId) => call('POST', `${this.base}/mmo/enter`, { token: this.access, body: { characterId } });

  /** The localStorage entries the web client reads (`mmo-auth.ts`): the page starts signed in. */
  storage() {
    return {
      'mmo.accessToken': this.access,
      'mmo.refreshToken': this.refresh,
      'mmo.email': this.email,
      'mmo.deviceId': this.deviceId,
      'mmo.userId': this.userId,
    };
  }
}
