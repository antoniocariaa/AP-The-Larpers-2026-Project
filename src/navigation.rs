//! Route planning under a changing wind: one greedy step at a time, with a memory of where we have been.

use std::collections::{BTreeMap, BTreeSet};

use geometry::{Cell, Map};
use shared::{Round, Seed};

/// Chooses where to sail next.
#[derive(Debug)]
pub struct Navigator {
    seed: Seed,
    /// How many times we stood on each cell during the current trip.
    visits: BTreeMap<Cell, u32>,
    /// Where the current trip is going: a new destination starts a new memory.
    goals: Vec<Cell>,
}

impl Navigator {
    /// A navigator for the weather seed received in `Welcome`.
    #[must_use]
    pub fn new(seed: Seed) -> Self {
        todo!()
    }

    /// The neighbouring cell to sail into now, or `None` to stay where we are.
    ///
    /// Among the cells we may enter it takes the one with the smallest
    /// `distance to the nearest goal + times we already stood there`, plus the rock cost.
    pub fn next_step<T: Map>(
        &mut self,
        map: &T,
        from: Cell,
        goals: &[Cell],
        round: Round,
        blocked: &BTreeSet<Cell>,
        rock_cost: Option<u32>,
    ) -> Option<Cell> {
        todo!()
    }

    /// Neighbouring water cells that can be entered in this round.
    pub fn legal_moves<T: Map>(&self, map: &T, from: Cell, round: Round, blocked: &BTreeSet<Cell>) -> Vec<Cell> {
        todo!()
    }
}
