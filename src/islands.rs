//! What we know about each Island.

use std::collections::BTreeMap;

use geometry::{Cell, Map};
use shared::{IslandId, Round};

/// How far our business with an Island has gone.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Progress {
    /// No Clue yet.
    Unvisited,
    /// A Clue that may still be weakened.
    Weak,
    /// The Island said `NothingMore`: we hold the full Clue.
    Done,
}

/// One Island as seen by our Ship.
#[derive(Debug)]
pub struct Island {
    /// The water cells beside the Island, clear water first.
    pub anchorages: Vec<Cell>,
    /// State of the deal.
    pub progress: Progress,
    /// Do not ask before this round.
    pub ready_at: Round,
    /// Do not sail back before this round.
    pub cooldown_until: Round,
}

/// Finds every Island on the map and the water cells beside it.
pub fn survey<T: Map>(map: &T) -> BTreeMap<IslandId, Island> {
    todo!()
}
