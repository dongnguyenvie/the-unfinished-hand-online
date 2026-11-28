//! Which live instance a character goes to (mmo.md §6.4 point 2).

/// A live instance of the target `(zone_key, realm, tier)` as placement sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Candidate {
    pub channel: u16,
    /// Players connected (node) plus tickets not yet connected (API claims).
    pub load: u32,
    pub soft_cap: u32,
    /// Members of the character's party in this instance.
    pub party: u32,
    /// Members of the character's guild in this instance.
    pub guild: u32,
}

/// The order to try candidates in (indexes into `c`): only those under their soft cap; first
/// the party majority, then the guild majority, then the fullest (keeps zones lively), then
/// the lowest channel. Writes into `out` (cleared).
pub fn pick(c: &[Candidate], out: &mut Vec<usize>) {
    out.clear();
    out.extend((0..c.len()).filter(|&i| c[i].load < c[i].soft_cap));
    out.sort_by(|&a, &b| {
        let (a, b) = (&c[a], &c[b]);
        b.party
            .cmp(&a.party)
            .then(b.guild.cmp(&a.guild))
            .then(b.load.cmp(&a.load))
            .then(a.channel.cmp(&b.channel))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(channel: u16, load: u32, party: u32, guild: u32) -> Candidate {
        Candidate {
            channel,
            load,
            soft_cap: 80,
            party,
            guild,
        }
    }

    #[test]
    fn party_then_guild_then_fullest_under_the_soft_cap() {
        let mut out = Vec::new();
        let list = [
            c(1, 79, 0, 0),
            c(2, 80, 5, 5),
            c(3, 10, 0, 2),
            c(4, 40, 1, 0),
        ];
        pick(&list, &mut out);
        // Channel 2 is at its soft cap; 4 has a party member, 3 guild members, 1 is fullest.
        assert_eq!(out, vec![3, 2, 0]);
        pick(&[c(1, 10, 0, 0), c(2, 30, 0, 0)], &mut out);
        assert_eq!(out, vec![1, 0]);
        pick(&[], &mut out);
        assert!(out.is_empty());
    }
}
