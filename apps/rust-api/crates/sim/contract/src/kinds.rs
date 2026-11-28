//! Entity kinds, the value of `Meta.kind`.

use crate::ContractEnum;

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, ContractEnum)]
pub enum Kind {
    Player = 0,
    Projectile = 1,
    DecoRock = 2,
    DecoTree = 3,
    DecoCrate = 4,
    DecoCrystal = 5,
    /// MMO zone frames (`docs/specs/mmo.md` §9.4): one per `ZKind`, with a `ZoneMeta` each.
    ZoneAvatar = 6,
    ZoneMonster = 7,
    ZoneNpc = 8,
    ZoneDrop = 9,
    /// A monster shot.
    ZoneMissile = 10,
    /// A monster cloud or fire patch.
    ZoneArea = 11,
    /// A tamer companion.
    ZonePet = 12,
}
