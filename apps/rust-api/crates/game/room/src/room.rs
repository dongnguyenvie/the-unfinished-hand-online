//! What the zone room shares with the room kinds it replaced: the step and publish reports, the
//! small fixed FIFO and the result of one send.

#[derive(Clone, Copy, Debug, Default)]
pub struct StepReport {
    pub tick: u32,
    pub inputs_late: u16,
    pub inputs_missing: u16,
    pub inputs_early: u16,
    pub overflow: u16,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PublishReport {
    pub frames: u16,
    pub bytes: u32,
    pub drops: u16,
    pub kicks: u8,
    pub arena_grew: bool,
}

/// A small fixed FIFO (no allocation after `new`).
pub(crate) struct Fifo<T: Copy, const N: usize> {
    items: [T; N],
    head: usize,
    len: usize,
}

impl<T: Copy, const N: usize> Fifo<T, N> {
    /// `fill` only initializes the storage.
    pub fn new(fill: T) -> Self {
        Self {
            items: [fill; N],
            head: 0,
            len: 0,
        }
    }
    pub fn push(&mut self, v: T) -> bool {
        if self.len == N {
            return false;
        }
        self.items[(self.head + self.len) % N] = v;
        self.len += 1;
        true
    }
    pub fn peek(&self) -> Option<&T> {
        (self.len > 0).then(|| &self.items[self.head])
    }
    pub fn pop(&mut self) -> Option<T> {
        let v = *self.peek()?;
        self.head = (self.head + 1) % N;
        self.len -= 1;
        Some(v)
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn get(&self, i: usize) -> T {
        self.items[(self.head + i) % N]
    }
}

pub(crate) enum Sent {
    Ok,
    Full,
    Closed,
}
