//! Gold accounting for the sink and faucet rollup (`docs/specs/mmo.md` §13.8, P22): what each
//! avatar's purse gained or lost by reason since the last save. The save writes one `Gold`
//! ledger row per reason that moved. Crafting, market, mail and trade gold have their own ledger
//! rows and are not counted here. Fixed arrays: no allocation.

use crate::zone::world::ZoneWorld;

/// Why gold moved.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GoldReason {
    /// Gold picked up.
    Loot,
    /// Quest rewards, bounty and quest pay.
    Quest,
    /// Items and materials sold to a vendor.
    VendorSell,
    /// Vendor stock bought.
    VendorBuy,
    BuyBack,
    Repair,
    /// Potion refills, brewing and tonics.
    Potions,
    Gamble,
    Respec,
    Vendetta,
    /// Gold dropped at a death (out) and picked up again (in).
    Satchel,
    /// Rift rewards (§14.3).
    Rift,
    /// The fare of a jump from away from a waystone (§13.8).
    WaystoneFare,
}

impl GoldReason {
    pub const ALL: [Self; 13] = [
        Self::Loot,
        Self::Quest,
        Self::VendorSell,
        Self::VendorBuy,
        Self::BuyBack,
        Self::Repair,
        Self::Potions,
        Self::Gamble,
        Self::Respec,
        Self::Vendetta,
        Self::Satchel,
        Self::Rift,
        Self::WaystoneFare,
    ];

    /// `character_ledger.ref` and `economy_daily.reason`.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Loot => "loot",
            Self::Quest => "quest",
            Self::VendorSell => "vendor_sell",
            Self::VendorBuy => "vendor_buy",
            Self::BuyBack => "buy_back",
            Self::Repair => "repair",
            Self::Potions => "potions",
            Self::Gamble => "gamble",
            Self::Respec => "respec",
            Self::Vendetta => "vendetta",
            Self::Satchel => "satchel",
            Self::Rift => "rift",
            Self::WaystoneFare => "waystone_fare",
        }
    }
}

/// Signed gold per [`GoldReason`].
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct GoldFlows([i64; GoldReason::ALL.len()]);

impl GoldFlows {
    pub fn add(&mut self, reason: GoldReason, delta: i64) {
        let n = &mut self.0[reason as usize];
        *n = n.saturating_add(delta);
    }

    pub fn merge(&mut self, other: &Self) {
        for (n, d) in self.0.iter_mut().zip(other.0) {
            *n = n.saturating_add(d);
        }
    }

    /// The reasons that moved gold.
    pub fn moved(&self) -> impl Iterator<Item = (GoldReason, i64)> + '_ {
        GoldReason::ALL
            .into_iter()
            .map(|r| (r, self.0[r as usize]))
            .filter(|&(_, n)| n != 0)
    }
}

/// Counts `delta` gold of avatar `a`.
pub(crate) fn note(w: &mut ZoneWorld, a: usize, reason: GoldReason, delta: i64) {
    if let Some(f) = w.gold_flows.get_mut(a) {
        f.add(reason, delta);
    }
}
