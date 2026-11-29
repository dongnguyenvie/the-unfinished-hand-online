//! The pump (`spawn_blocking`: crossbeam → tokio) and the dispatcher on the side runtime.

use std::sync::Arc;

use crossbeam_channel::{Receiver, Sender};
use rb_game_shard::{Effect, ShardMetrics};
use tokio::sync::mpsc;

use crate::state::HostState;

pub(crate) enum Pumped {
    Effect(Box<Effect>),
    Metrics(Box<ShardMetrics>),
}

/// Blocks on the shard queues and forwards to the dispatcher. Ends when every shard is gone.
pub(crate) fn pump(
    effects: Receiver<Effect>,
    metrics: Receiver<Box<ShardMetrics>>,
    out: mpsc::Sender<Pumped>,
) {
    let mut metrics_open = true;
    loop {
        let item = if metrics_open {
            crossbeam_channel::select! {
                recv(effects) -> e => match e {
                    Ok(e) => Pumped::Effect(Box::new(e)),
                    Err(_) => return,
                },
                recv(metrics) -> m => match m {
                    Ok(m) => Pumped::Metrics(m),
                    Err(_) => {
                        metrics_open = false;
                        continue;
                    }
                },
            }
        } else {
            match effects.recv() {
                Ok(e) => Pumped::Effect(Box::new(e)),
                Err(_) => return,
            }
        };
        if out.blocking_send(item).is_err() {
            return;
        }
    }
}

pub(crate) async fn dispatch(
    host: Arc<HostState>,
    mut rx: mpsc::Receiver<Pumped>,
    empty: Vec<Sender<Box<ShardMetrics>>>,
) {
    while let Some(item) = rx.recv().await {
        match item {
            Pumped::Metrics(mut m) => {
                host.metrics.merge(&mut m);
                let shard = usize::from(m.shard);
                if let Some(tx) = empty.get(shard) {
                    let _ = tx.try_send(m);
                }
            }
            Pumped::Effect(e) => handle(&host, *e),
        }
    }
}

fn handle(host: &Arc<HostState>, e: Effect) {
    let Some(e) = crate::zone::handle(host, e) else {
        return;
    };
    match e {
        Effect::DropSession(parts) => drop(parts),
        Effect::Stopped { shard } => tracing::info!(shard, "shard stopped"),
        // Handled by `zone::handle`.
        Effect::ZoneStarted { .. }
        | Effect::Zone { .. }
        | Effect::ZoneSave { .. }
        | Effect::DropRecord(_)
        | Effect::ZoneClosed { .. }
        | Effect::ZoneFailed { .. }
        | Effect::ZoneJoinFailed { .. } => {}
    }
}
