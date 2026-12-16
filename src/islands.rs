//! What we know about each Island.

use std::collections::{BTreeMap, BTreeSet};

use geometry::{Cell, Map, Terrain};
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
    let mut beside: BTreeMap<IslandId, BTreeSet<Cell>> = BTreeMap::new();
    for cell in map.water_cells() {
        for next in cell.neighbours() {
            if let Some(Terrain::Island(id)) = map.terrain(next) {
                beside.entry(id).or_default().insert(cell);
            }
        }
    }
    beside
        .into_iter()
        .map(|(id, cells)| {
            let island = Island {
                anchorages: anchorages(map, cells),
                progress: Progress::Unvisited,
                ready_at: 0,
                cooldown_until: 0,
            };
            (id, island)
        })
        .collect()
}

/// Every water cell beside the Island. Rocks go last: a damaged Ship cannot enter one.
fn anchorages<T: Map>(map: &T, cells: BTreeSet<Cell>) -> Vec<Cell> {
    let mut anchorages: Vec<Cell> = cells.into_iter().collect();
    anchorages.sort_by_key(|&c| (map.terrain(c) != Some(Terrain::Clear), c));
    anchorages
}
