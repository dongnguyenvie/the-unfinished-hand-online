//! Every shipped class with branches, every choice: a node of a branch that is neither the main
//! nor the second never takes a point, and the second lends only skills and their enhancements.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::LazyLock;

use rb_sim_content::common::Cluster;
use rb_sim_content::ids::{BranchId, ClassId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_world::rpg::branch::{BranchLock, Branches};
use rb_sim_world::rpg::tree::{NodeKind, build_tree};

static CONTENT: LazyLock<Content> = LazyLock::new(|| {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../../content/gen/content.bin"
    );
    let bytes =
        std::fs::read(path).expect("content/gen/content.bin missing; run `pnpm generate` first");
    Content::decode(&bytes).expect("valid content.bin")
});

fn db() -> &'static ContentDb {
    &CONTENT.db
}

#[test]
fn an_unchosen_branch_takes_no_point_in_any_class() {
    let db = db();
    let mut checked = 0;
    for c in 0..db.classes.len() {
        let class = ClassId(c as u16);
        let own: Vec<BranchId> = (0..db.branches.len())
            .map(|b| BranchId(b as u16))
            .filter(|b| db.branches.get(b.index()).unwrap().class == class)
            .collect();
        if own.is_empty() {
            continue;
        }
        let tree = build_tree(db, class);
        for &main in &own {
            let seconds =
                std::iter::once(None).chain(own.iter().filter(|&&b| b != main).map(|&b| Some(b)));
            for second in seconds {
                let choice = Branches {
                    main: Some(main),
                    second,
                };
                for level in [15, 60] {
                    for n in tree.nodes() {
                        let Some(b) = n.branch else { continue };
                        let got = choice.node_open(db, n, level);
                        let lent = matches!(n.kind(), NodeKind::Skill | NodeKind::Enhance)
                            && n.cluster != Cluster::Ultimate;
                        if b == main {
                            continue;
                        }
                        if Some(b) == second {
                            if lent {
                                assert_eq!(
                                    got,
                                    Ok(()),
                                    "{c} {main:?} {second:?} node {:?}",
                                    n.index
                                );
                            } else {
                                assert_eq!(
                                    got,
                                    Err(BranchLock::SecondOnlyLends),
                                    "{c} node {:?}",
                                    n.index
                                );
                            }
                        } else {
                            assert_eq!(
                                got,
                                Err(BranchLock::Other),
                                "{c} {main:?} {second:?} node {:?}",
                                n.index
                            );
                        }
                        checked += 1;
                    }
                }
            }
        }
    }
    assert!(checked > 0);
    println!("checked {checked} node and choice pairs");
}
