// What a chat line's channel looks like (client.md §9.5): its colour class, shared by the chat log (`#log p.<class>`)
// and the phone's chat preview (`.chat-preview .<class>`, chat-preview.tsx), and its tag ("[Thế giới]") in the 'all' tab
// and the preview. mmo.css holds the colours (`--chat-<class>`).
import { t, type MessageKey } from '../../shared/i18n';
import { CHANNEL } from './social';

const CLASS: Record<number, string> = {
  [CHANNEL.say]: 'say',
  [CHANNEL.yell]: 'yell',
  [CHANNEL.party]: 'party',
  [CHANNEL.raid]: 'party',
  [CHANNEL.guild]: 'guild',
  [CHANNEL.whisper]: 'whisper',
  [CHANNEL.offline]: 'system',
  [CHANNEL.system]: 'system',
  [CHANNEL.zone]: 'zone',
  [CHANNEL.world]: 'zone',
};

const TAG_KEY: Record<string, MessageKey> = {
  say: 'social.tab.say',
  yell: 'social.tab.say',
  party: 'social.tab.party',
  guild: 'social.tab.guild',
  whisper: 'social.tab.whisper',
  zone: 'social.tab.world',
  system: 'social.tab.system',
};

/** The colour class of a channel's lines; '' for one not known. */
export function channelClass(channel: number): string {
  return CLASS[channel] ?? '';
}

/** Resolved tags by class. */
const TAGS = new Map<string, string>();

/** "[Gần]", "[Thế giới]", …: the channel's tab name, resolved once; '' for a channel not known. */
export function chatTag(channel: number): string {
  const cls = channelClass(channel);
  let tag = TAGS.get(cls);
  if (tag === undefined) {
    const key = TAG_KEY[cls];
    tag = key ? `[${t(key)}]` : '';
    TAGS.set(cls, tag);
  }
  return tag;
}
