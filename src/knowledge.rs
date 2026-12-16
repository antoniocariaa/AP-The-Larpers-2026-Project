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

impl Knowledge {
    /// Starts from every cell that generation could have chosen.
    pub fn new<T: Map>(map: &T) -> Self {
        todo!()
    }

    /// Cells that can still hold the Treasure, in ascending order.
    #[must_use]
    pub fn candidates(&self) -> &[Cell] {
        todo!()
    }

    /// Applies a Clue told by an Island. We narrow what we already have (Main 2.1).
    pub fn learn_truth(&mut self, clue: Clue) {
        todo!()
    }

    /// Removes a cell somebody declared without winning.
    pub fn rule_out(&mut self, cell: Cell) {
        todo!()
    }

    /// The nearest candidate to `from`.
    #[must_use]
    pub fn best_guess(&self, from: Cell) -> Option<Cell> {
        todo!()
    }
}
