//! What we know about the Treasure: the cells where it can still be.

use std::collections::BTreeSet;

use clues::Clue;
use geometry::{Cell, Map};

/// Deduction state.
///
/// `candidates` only ever shrinks, and only with what Islands tell us and with failed declarations.
#[derive(Debug)]
pub struct Knowledge {
    candidates: Vec<Cell>,
    truths: BTreeSet<Clue>,
}

/// clear water, not beside land, not a corner nor beside one.
pub fn may_hold_treasure<T: Map>(map: &T, cell: Cell) -> bool {
    cell.neighbours().iter().all(|&n| !map.is_land(n)) && map.corners().iter().all(|&c| c.distance(cell) > 1)
}

impl Knowledge {
    /// Starts from every cell that generation could have chosen.
    pub fn new<T: Map>(map: &T) -> Self {
        Self {
            candidates: map.clear_cells().filter(|&c| may_hold_treasure(map, c)).collect(),
            truths: BTreeSet::new(),
        }
    }

    /// Cells that can still hold the Treasure, in ascending order.
    #[must_use]
    pub fn candidates(&self) -> &[Cell] {
        &self.candidates
    }

    /// Applies a Clue told by an Island. We narrow what we already have (Main 2.1).
    pub fn learn_truth(&mut self, clue: Clue) {
        if self.truths.insert(clue) {
            self.candidates.retain(|&c| clue.holds(c));
        }
    }

    /// Removes a cell somebody declared without winning.
    pub fn rule_out(&mut self, cell: Cell) {
        self.candidates.retain(|&c| c != cell);
    }

    /// The nearest candidate to `from`.
    #[must_use]
    pub fn best_guess(&self, from: Cell) -> Option<Cell> {
        self.candidates.iter().copied().min_by_key(|&c| (from.distance(c), c))
    }
}
