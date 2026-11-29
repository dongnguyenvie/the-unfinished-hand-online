// Chat history and the World login line (issue 114, mmo.md §11.1): A speaks on the World tab before anyone else is
// on; B, who comes in later, finds those lines (with their times) and A's login line; C comes in and B sees C's
// login line live.
import { stores } from '../lib/page.mjs';

const LINES = ['history one', 'history two', 'history three'];

/** The lines of B's log as plain data. */
const logOf = (p) =>
  stores(p, (s) =>
    s.social.chat.value.map((l) => ({ channel: l.channel, name: l.name, text: l.text, at: l.at, notice: l.notice })),
  );

export default {
  title: 'A player who joins late reads the last public lines, and World says who came online.',
  async run(c) {
    let a;
    let b;
    let cc;
    await c.step('A comes in alone and speaks three lines on the World tab', async ({ shot }) => {
      a = await c.newPlayer({ name: 'Aria' });
      for (const text of LINES) {
        await stores(
          a,
          (s, t) => {
            s.social.openTab('world');
            s.social.draft.value = t;
            return s.social.say();
          },
          text,
        );
      }
      await a.waitFor(`s.social.chat.some(l => l.text === '${LINES[2]}')`, 15_000);
      await shot(a, 'a-said');
      return `${a.character.name} said ${LINES.length} lines`;
    });

    await c.step('B comes in later and finds them, in order, with times, and A’s login line', async ({ shot }) => {
      const before = Date.now();
      b = await c.newPlayer({ name: 'Bryn' });
      await b.waitFor(`s.social.chat.some(l => l.text === '${LINES[2]}')`, 20_000);
      await stores(b, (s) => s.social.openTab('world'));
      const log = await logOf(b);
      const said = log.filter((l) => LINES.includes(l.text));
      c.assert(said.length === LINES.length, `B has ${said.length} of the lines: ${JSON.stringify(log)}`);
      c.assert(
        said.every((l, i) => l.text === LINES[i] && l.name === a.character.name),
        `out of order: ${JSON.stringify(said)}`,
      );
      c.assert(
        said.every((l) => l.at > 0 && l.at <= before),
        `lines without the server time: ${JSON.stringify(said)}`,
      );
      const login = log.find((l) => l.notice && l.name === a.character.name);
      c.assert(login, `no login line for A in B's log: ${JSON.stringify(log)}`);
      await shot(b, 'b-history');
      return `B sees ${said.length} kept lines and "${login.text}"`;
    });

    await c.step('C comes in; B sees C’s login line on World', async ({ shot }) => {
      cc = await c.newPlayer({ name: 'Cass' });
      const name = cc.character.name;
      await b.waitFor(`s.social.chat.some(l => l.notice && l.name === ${JSON.stringify(name)})`, 20_000);
      const log = await logOf(b);
      const line = log.find((l) => l.notice && l.name === name);
      c.assert(line.text.includes(name), `the login line does not name C: ${line.text}`);
      await shot(b, 'b-login-line');
      return `B sees "${line.text}"`;
    });

    await c.step('C reloads the page and enters the same hero again: no second login line', async () => {
      const name = cc.character.name;
      await cc.enterGame();
      await new Promise((r) => setTimeout(r, 5_000));
      const count = (await logOf(b)).filter((l) => l.notice && l.name === name).length;
      c.assert(count === 1, `B has ${count} login lines for C after C came back`);
      return 'still one login line for C';
    });
  },
};
