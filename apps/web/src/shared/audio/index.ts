// Sound (docs/audio.md): `gameAudio.play(name, payload)`, the settings' shape and the scapes of our places.
export { FAMILY_CUES, type FamilyCues } from './creature-sounds';
export { gameAudio, type AudioTap, type GameAudio } from './engine';
export { DEFAULT_AUDIO, MIX_KEYS, parseAudio, type AudioSettings, type MixKey } from './mix';
export { bossScape, scapeFor, scapeName, TITLE_SCAPE, zonePrefix } from './scapes';
export { CUE_SOUNDS } from './story-sounds';
export type { Scape, SoundPayload } from './vendor/audio';
