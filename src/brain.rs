//! The decisions. No channels and no clock here, so every rule can be tested.

use std::collections::{BTreeMap, BTreeSet};

use geometry::{Cell, Map};
use logging::LogContext;
use messages::harness_prelude::{Action, Letter};
use shared::{IslandId, Params, Round, Seed, ShipId};
use views::ShipView;

mod reactions;

use crate::islands::Island;
use crate::knowledge::Knowledge;
use crate::navigation::Navigator;
use crate::rivals::Rival;

/// Our own state, copied from the latest view.
#[derive(Copy, Clone, Debug)]
struct Me {
    at: Cell,
    hull: u32,
}

/// The whole mind of the Ship.
pub struct Brain<T: Map> {
    id: ShipId,
    params: Params,
    map: T,
    navigator: Navigator,
    knowledge: Knowledge,
    islands: BTreeMap<IslandId, Island>,
    rivals: BTreeMap<ShipId, Rival>,
    berth: Option<IslandId>,
    last_action: Action,
}

impl<T: Map> Brain<T> {
    /// Builds the initial state from the content of `Welcome`.
    pub fn new(id: ShipId, roster: &[ShipId], params: Params, map: T, weather_seed: Seed) -> Self {
        todo!()
    }

    /// Our identifier.
    #[must_use]
    pub fn me(&self) -> ShipId {
        todo!()
    }

    /// The deduction state.
    #[cfg(test)]
    pub fn knowledge(&self) -> &Knowledge {
        todo!()
    }

    fn ctx(&self, round: Round) -> LogContext {
        todo!()
    }

    /// Chooses the action for an open round. The letters stay empty until Part 2.
    pub fn open_round(&mut self, round: Round, view: &ShipView) -> (Action, Vec<Letter>) {
        todo!()
    }

    /// Living rivals in sight.
    fn foes(&self) -> impl Iterator<Item = (ShipId, Cell, &Rival)> {
        self.rivals
            .iter()
            .filter(|&(_, r)| !r.sunk)
            .filter_map(|(&id, r)| r.position.map(|at| (id, at, r)))
    }

    /// Whether a shot can travel between two cells.
    fn in_range(&self, from: Cell, to: Cell) -> bool {
        todo!()
    }

    fn occupied(&self) -> BTreeSet<Cell> {
        todo!()
    }

    fn back_off(&mut self, id: IslandId, until: Round) {
        todo!()
    }
}
