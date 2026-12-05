// The one bearer request of the MMO's REST clients (`MmoApi`, `MmoAuth`): an optional JSON body, and one more try after a
// 401 once the access token is renewed. The caller reads the answer, refusals included.

export type AuthedFetch = (method: string, path: string, body?: unknown, signal?: AbortSignal) => Promise<Response>;

/**
 * `token` is read at every send. `renew` is asked on a 401: it gives the renewal to wait for before the second send, or
 * null when the token cannot be renewed and the 401 stands. A failed renewal rejects the request.
 */
export function authedFetch(base: string, token: () => string, renew: () => Promise<unknown> | null): AuthedFetch {
  return async (method, path, body, signal) => {
    const send = (): Promise<Response> =>
      fetch(`${base}${path}`, {
        method,
        signal,
        headers: {
          Authorization: `Bearer ${token()}`,
          ...(body === undefined ? {} : { 'Content-Type': 'application/json' }),
        },
        body: body === undefined ? undefined : JSON.stringify(body),
      });
    const res = await send();
    if (res.status !== 401) return res;
    const renewal = renew();
    if (!renewal) return res;
    await renewal;
    return send();
  };
}
