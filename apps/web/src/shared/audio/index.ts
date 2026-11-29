// Sound (docs/audio.md): `gameAudio.play(name, payload)`, the settings' shape and the scapes of our places.
export { gameAudio, type AudioTap, type GameAudio } from './engine';
export { DEFAULT_AUDIO, MIX_KEYS, parseAudio, type AudioSettings, type MixKey } from './mix';
export { scapeFor, scapeName, TITLE_SCAPE, zonePrefix } from './scapes';
export type { Scape, SoundPayload } from './vendor/audio';
