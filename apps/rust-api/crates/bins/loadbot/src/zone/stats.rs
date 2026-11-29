//! What one zone bot measured, and the sum over all of them. Traffic, latencies and rates count
//! only inside the measuring window (after every bot is ready); setup numbers count always.

use std::collections::{BTreeMap, BTreeSet};

use hdrhistogram::Histogram;
use rb_sim_netcode::zone::ActionCode;

/// 1 µs .. 60 s at 2 significant figures: a few KB per histogram, so every bot owns a few.
pub fn histogram() -> Histogram<u32> {
    match Histogram::new_with_bounds(1, 60_000_000, 2) {
        Ok(h) => h,
        Err(e) => unreachable!("constant histogram bounds: {e:?}"),
    }
}

/// Kept per error kind: the first message, for the report.
#[derive(Clone, Debug, Default)]
pub struct ErrorCount {
    pub count: u64,
    pub first: String,
}

#[derive(Clone, Debug)]
pub struct ZoneBotStats {
    /// Setup: the e-mail code sign-in, the first `/mmo/enter`, and that entry's `ZoneWelcome`.
    pub sign_in_us: u64,
    pub enter_rest_us: u64,
    pub enter_us: u64,
    /// Setup failed at this stage (the bot did not run).
    pub failed_at: Option<&'static str>,
    pub errors: BTreeMap<&'static str, ErrorCount>,

    pub bytes_in: u64,
    pub bytes_out: u64,
    pub msgs_in: u64,
    pub msgs_out: u64,
    pub deltas: u64,
    pub delta_gap_us: Histogram<u32>,
    pub rtt_us: Histogram<u32>,
    /// The server's lead feedback on each delta (its minimum over 32 inputs), µs, 0 when late.
    pub lead_us: Histogram<u32>,
    /// Deltas whose lead feedback was below zero: that bot's newest input reached the room late.
    pub lead_negative: u64,
    /// How late a bot woke for its clock's next tick, µs (tokio's timer plus the OS's).
    pub wake_late_us: Histogram<u32>,
    /// The bot's own input tick minus the delta's tick as each delta arrives, + 100.
    pub ahead_ticks: Histogram<u32>,
    /// Per bot (in the totals): the share of its deltas with a negative lead, %.
    pub bot_negative_pct: Histogram<u32>,
    pub decode_errors: u64,
    pub resyncs: u64,
    pub corrections: u64,
    pub max_entities: u32,

    pub actions_sent: u64,
    pub actions_ok: u64,
    pub actions_limited: u64,
    pub actions_invalid: u64,
    pub actions_unsupported: u64,
    pub casts: u64,
    pub spawns: u64,
    pub chat_out: u64,
    pub chat_in: u64,

    pub debug_ops: u64,
    pub debug_op_errors: u64,
    /// Setup ops sent again: the level did not show in time (published before the node listened).
    pub setup_resent: u64,

    /// Completed zone transfers (ZoneTransfer → `/mmo/transfer` → next `ZoneWelcome`).
    pub transfers: u64,
    pub transfers_measured: u64,
    pub transfers_failed: u64,
    pub transfer_us: Histogram<u32>,
    pub instances: BTreeSet<String>,

    pub market_browses: u64,
    pub market_sent: u64,
    pub market_ok: u64,
    pub market_refused: u64,

    /// Sessions lost while measuring / during setup, by reason.
    pub lost: BTreeMap<&'static str, u64>,
    pub lost_setup: u64,
    pub reentered: u64,
}

impl Default for ZoneBotStats {
    fn default() -> Self {
        Self {
            sign_in_us: 0,
            enter_rest_us: 0,
            enter_us: 0,
            failed_at: None,
            errors: BTreeMap::new(),
            bytes_in: 0,
            bytes_out: 0,
            msgs_in: 0,
            msgs_out: 0,
            deltas: 0,
            delta_gap_us: histogram(),
            rtt_us: histogram(),
            lead_us: histogram(),
            lead_negative: 0,
            wake_late_us: histogram(),
            ahead_ticks: histogram(),
            bot_negative_pct: histogram(),
            decode_errors: 0,
            resyncs: 0,
            corrections: 0,
            max_entities: 0,
            actions_sent: 0,
            actions_ok: 0,
            actions_limited: 0,
            actions_invalid: 0,
            actions_unsupported: 0,
            casts: 0,
            spawns: 0,
            chat_out: 0,
            chat_in: 0,
            debug_ops: 0,
            debug_op_errors: 0,
            setup_resent: 0,
            transfers: 0,
            transfers_measured: 0,
            transfers_failed: 0,
            transfer_us: histogram(),
            instances: BTreeSet::new(),
            market_browses: 0,
            market_sent: 0,
            market_ok: 0,
            market_refused: 0,
            lost: BTreeMap::new(),
            lost_setup: 0,
            reentered: 0,
        }
    }
}

impl ZoneBotStats {
    pub fn fail(&mut self, stage: &'static str, why: &str) {
        self.failed_at.get_or_insert(stage);
        self.count_error(stage, why);
    }

    pub fn count_error(&mut self, kind: &'static str, why: &str) {
        let e = self.errors.entry(kind).or_default();
        if e.count == 0 {
            e.first = why.chars().take(160).collect();
        }
        e.count += 1;
    }

    pub fn lost(&mut self, why: &'static str, measuring: bool) {
        if measuring {
            *self.lost.entry(why).or_default() += 1;
        } else {
            self.lost_setup += 1;
        }
    }

    pub fn action_result(&mut self, code: ActionCode) {
        match code {
            ActionCode::Ok => self.actions_ok += 1,
            ActionCode::RateLimited => self.actions_limited += 1,
            ActionCode::Invalid => self.actions_invalid += 1,
            ActionCode::Unsupported => self.actions_unsupported += 1,
        }
    }

    /// Adds `o` into `self` (setup times: the largest).
    pub fn merge(&mut self, o: &ZoneBotStats) {
        self.sign_in_us = self.sign_in_us.max(o.sign_in_us);
        self.enter_rest_us = self.enter_rest_us.max(o.enter_rest_us);
        self.enter_us = self.enter_us.max(o.enter_us);
        for (k, e) in &o.errors {
            let mine = self.errors.entry(k).or_default();
            if mine.count == 0 {
                mine.first.clone_from(&e.first);
            }
            mine.count += e.count;
        }
        let add = |h: &mut Histogram<u32>, o: &Histogram<u32>| {
            let _ = h.add(o);
        };
        add(&mut self.delta_gap_us, &o.delta_gap_us);
        add(&mut self.rtt_us, &o.rtt_us);
        add(&mut self.lead_us, &o.lead_us);
        add(&mut self.wake_late_us, &o.wake_late_us);
        self.lead_negative += o.lead_negative;
        add(&mut self.ahead_ticks, &o.ahead_ticks);
        add(&mut self.bot_negative_pct, &o.bot_negative_pct);
        if !o.lead_us.is_empty() {
            self.bot_negative_pct
                .saturating_record((o.lead_negative * 100 / o.lead_us.len()).max(1));
        }
        add(&mut self.transfer_us, &o.transfer_us);
        self.bytes_in += o.bytes_in;
        self.bytes_out += o.bytes_out;
        self.msgs_in += o.msgs_in;
        self.msgs_out += o.msgs_out;
        self.deltas += o.deltas;
        self.decode_errors += o.decode_errors;
        self.resyncs += o.resyncs;
        self.corrections += o.corrections;
        self.max_entities = self.max_entities.max(o.max_entities);
        self.actions_sent += o.actions_sent;
        self.actions_ok += o.actions_ok;
        self.actions_limited += o.actions_limited;
        self.actions_invalid += o.actions_invalid;
        self.actions_unsupported += o.actions_unsupported;
        self.casts += o.casts;
        self.spawns += o.spawns;
        self.chat_out += o.chat_out;
        self.chat_in += o.chat_in;
        self.debug_ops += o.debug_ops;
        self.debug_op_errors += o.debug_op_errors;
        self.setup_resent += o.setup_resent;
        self.transfers += o.transfers;
        self.transfers_measured += o.transfers_measured;
        self.transfers_failed += o.transfers_failed;
        self.instances.extend(o.instances.iter().cloned());
        self.market_browses += o.market_browses;
        self.market_sent += o.market_sent;
        self.market_ok += o.market_ok;
        self.market_refused += o.market_refused;
        for (k, n) in &o.lost {
            *self.lost.entry(k).or_default() += n;
        }
        self.lost_setup += o.lost_setup;
        self.reentered += o.reentered;
    }
}
