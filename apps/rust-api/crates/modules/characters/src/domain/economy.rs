//! Sinks and faucets of the economy rollup (`docs/specs/mmo.md` §13.8, P22).

/// One `economy_daily` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EconomyRow {
    pub realm: u16,
    /// `LedgerKind` code.
    pub kind: i16,
    pub reason: String,
    pub gold_in: i64,
    pub gold_out: i64,
    /// Ledger rows that name an item.
    pub items: i32,
}

/// What a reason does to the gold of a realm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    /// Creates gold.
    Faucet,
    /// Destroys gold.
    Sink,
    /// Moves gold between characters (or into a hold and back).
    Transfer,
}

/// Everything not listed is a sink: vendor buys, repair, crafting ops (by their ledger ref),
/// respec, the market fee (and the fee of a refused listing coming back, `mail_return`, which
/// lowers it) and tax, the satchel (what is not picked up again).
pub fn flow_of(reason: &str) -> Flow {
    match reason {
        "loot" | "quest" | "rift" | "vendor_sell" | "mail_season" | "mail_gm" | "mail_event" => {
            Flow::Faucet
        }
        "trade" | "market_buy" | "market_cancel" | "mail_sale" | "mail_purchase"
        | "mail_refund" | "mail" => Flow::Transfer,
        _ => Flow::Sink,
    }
}

/// The gold a realm created and destroyed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RealmTotals {
    pub realm: u16,
    pub faucet: i64,
    pub sink: i64,
}

impl RealmTotals {
    pub fn net(&self) -> i64 {
        self.faucet.saturating_sub(self.sink)
    }
}

/// Totals per realm, in realm order.
pub fn totals(rows: &[EconomyRow]) -> Vec<RealmTotals> {
    let mut out: Vec<RealmTotals> = Vec::new();
    let mut sorted: Vec<&EconomyRow> = rows.iter().collect();
    sorted.sort_by_key(|r| r.realm);
    for r in sorted {
        if out.last().is_none_or(|t| t.realm != r.realm) {
            out.push(RealmTotals {
                realm: r.realm,
                ..RealmTotals::default()
            });
        }
        if let Some(t) = out.last_mut() {
            match flow_of(&r.reason) {
                Flow::Faucet => t.faucet += r.gold_in - r.gold_out,
                Flow::Sink => t.sink += r.gold_out - r.gold_in,
                Flow::Transfer => {}
            }
        }
    }
    out
}
