// Two accounts meet: say chat reaches the other, a party invite is accepted, party chat reaches only the party.
import { seeOther, stores, untilTrue } from '../lib/page.mjs';

export default {
  title: 'Two accounts chat in say, form a party through an invite, and chat in the party channel.',
  async run(c) {
    let a;
    let b;
    await c.step('Two accounts, two heroes in hearthmere, seeing each other', async ({ shot }) => {
      [a, b] = await Promise.all([c.newPlayer({ name: 'Aria' }), c.newPlayer({ name: 'Bryn' })]);
      await seeOther(a, b.character.name);
      await seeOther(b, a.character.name);
      await shot(a, 'together');
      return `${a.character.name} and ${b.character.name} see each other`;
    });

    await c.step('A says a line in say; B receives it', async ({ shot }) => {
      await stores(a, (s) => {
        s.social.openTab('say');
        s.social.draft.value = 'hello from the debug kit';
        return s.social.say();
      });
      await b.waitFor("s.social.chat.some(l => l.text === 'hello from the debug kit')", 15_000);
      await shot(b, 'chat');
      return 'B has the line';
    });

    await c.step('A invites B to a party; B accepts', async ({ shot }) => {
      c.assert(await stores(a, (s, name) => s.social.inviteToParty(name), b.character.name), 'the invite was refused');
      await untilTrue(
        'the invite to reach B',
        async () => {
          await stores(b, (s) => s.social.refresh());
          return stores(b, (s) => s.social.overview.value?.invites?.[0] ?? null);
        },
        { timeoutMs: 30_000, everyMs: 1_500 },
      );
      c.assert(await stores(b, (s) => s.social.accept(s.social.overview.value.invites[0])), 'accept failed');
      const members = await untilTrue(
        'B to be in a party of two',
        () =>
          stores(b, async (s) => {
            await s.social.refresh();
            const m = s.social.overview.value?.party?.members.length ?? 0;
            return m >= 2 ? m : 0;
          }),
        { timeoutMs: 20_000, everyMs: 1_000 },
      );
      await shot(b, 'party');
      return `invite accepted; party of ${members}`;
    });

    await c.step('A speaks in the party channel; B receives it', async ({ shot }) => {
      await stores(a, async (s) => {
        await s.social.refresh();
        s.social.openTab('party');
        s.social.draft.value = 'party line';
        return s.social.say();
      });
      await b.waitFor("s.social.chat.some(l => l.text === 'party line')", 15_000);
      await shot(b, 'party-chat');
      return 'B has the party line';
    });
  },
};
