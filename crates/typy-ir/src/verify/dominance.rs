//! Which blocks of a function dominate which: a block dominates another when every
//! path from the entry to the other goes through it, so a value it defines may be used
//! there.

use crate::instructions::{Successor, Terminator};
use crate::module::Function;

/// Returns, for each block of `function`, whether each block dominates it: whether
/// every path from the entry to it goes through that block, itself included. A block no
/// path reaches has every block as a dominator.
pub(super) fn dominators(function: &Function) -> Vec<Vec<bool>> {
    let count = function.blocks.len();
    let mut predecessors: Vec<Vec<usize>> = vec![Vec::new(); count];
    for (index, block) in function.blocks.iter().enumerate() {
        for successor in successors(&block.terminator) {
            if let Some(list) = predecessors.get_mut(successor.block.0 as usize) {
                list.push(index);
            }
        }
    }
    let mut dominators = vec![vec![true; count]; count];
    dominators[0] = (0..count).map(|other| other == 0).collect();
    let mut changed = true;
    while changed {
        changed = false;
        for index in 1..count {
            let mut next = vec![true; count];
            for &predecessor in &predecessors[index] {
                for (other, dominates) in next.iter_mut().enumerate() {
                    *dominates &= dominators[predecessor][other];
                }
            }
            next[index] = true;
            if next != dominators[index] {
                dominators[index] = next;
                changed = true;
            }
        }
    }
    dominators
}

/// Returns the block that dominates `index` most closely, the one with the most
/// dominators of its own, or none for a block no path reaches, which every block
/// dominates.
pub(super) fn immediate_dominator(dominators: &[Vec<bool>], index: usize) -> Option<usize> {
    if dominators[index].iter().all(|&dominates| dominates) {
        return None;
    }
    let depth = |block: usize| {
        dominators[block]
            .iter()
            .filter(|&&dominates| dominates)
            .count()
    };
    dominators[index]
        .iter()
        .enumerate()
        .filter(|&(other, &dominates)| dominates && other != index)
        .map(|(other, _)| other)
        .max_by_key(|&other| depth(other))
}

/// Returns the blocks `terminator` goes to.
fn successors(terminator: &Terminator) -> Vec<&Successor> {
    match terminator {
        Terminator::Return(_) | Terminator::Propagate => Vec::new(),
        Terminator::Jump(successor)
        | Terminator::Raise {
            error: successor, ..
        } => {
            vec![successor]
        }
        Terminator::Branch {
            then, otherwise, ..
        } => vec![then, otherwise],
        Terminator::Call { ok, error, .. } | Terminator::Raising { ok, error, .. } => {
            vec![ok, error]
        }
        Terminator::Match { arms, .. } => arms.iter().collect(),
    }
}
