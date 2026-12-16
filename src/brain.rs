//! The decisions. No channels and no clock here, so every rule can be tested.

use std::collections::{BTreeMap, BTreeSet};

use geometry::{Cell, Map, visible};
use logging::{Fields, LogContext, Source, trace};
use messages::harness_prelude::{Action, Letter};
use shared::{IslandId, Params, Round, Seed, ShipId};
use views::{ShipStatus, ShipView};

mod reactions;

use crate::islands::{self, Island, Progress};
use crate::knowledge::Knowledge;
use crate::navigation::Navigator;
use crate::rivals::Rival;

/// With this many candidates or fewer we go and try them.
const FEW: usize = 3;

/// Extra rounds we would rather sail than strike a rock.
const ROCK_COST: u32 = 6;

/// Rounds to reach the nearest anchorage of an Island we can still deal with before the cap.
/// `Moor` and `AskClue` take two more rounds once we are there.
fn distance_in_time(island: &Island, at: Cell, round: Round, cap: Round) -> Option<u32> {
    if island.progress == Progress::Done {
        return None;
    }
    let distance = island.anchorages.iter().map(|&a| at.distance(a)).min()?;
    (round.saturating_add(distance).saturating_add(2) < cap).then_some(distance)
}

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
        Self {
            id,
            navigator: Navigator::new(weather_seed),
            knowledge: Knowledge::new(&map),
            islands: islands::survey(&map),
            rivals: roster
                .iter()
                .filter(|&&s| s != id)
                .map(|&s| (s, Rival::default()))
                .collect(),
            params,
            map,
            berth: None,
            last_action: Action::Hold,
        }
    }

    /// Our identifier.
    #[must_use]
    pub fn me(&self) -> ShipId {
        self.id
    }

    /// The deduction state.
    #[cfg(test)]
    pub fn knowledge(&self) -> &Knowledge {
        &self.knowledge
    }

    fn ctx(&self, round: Round) -> LogContext {
        LogContext {
            round: Some(round),
            ship: Some(self.id),
            ..LogContext::new(Source::Ship(self.id))
        }
    }

    /// Chooses the action for an open round. The letters stay empty until Part 2.
    pub fn open_round(&mut self, round: Round, view: &ShipView) -> (Action, Vec<Letter>) {
        let ShipStatus::Afloat {
            position, hull, moored, ..
        } = &view.ship_status
        else {
            return (Action::Hold, Vec::new());
        };
        let me = Me {
            at: *position,
            hull: *hull,
        };
        for (id, seen) in view.ship_position.iter() {
            if let Some(rival) = self.rivals.get_mut(&id) {
                rival.position = *seen;
            }
        }
        if !*moored {
            self.berth = None;
        }
        let action = self.decide(me, round);
        let note = format!("{action:?}, {} candidates", self.knowledge.candidates().len());
        trace(self.ctx(round), Fields::default(), note);
        self.last_action = action;
        (action, Vec::new())
    }

    /// The priorities, from the most urgent to the least.
    fn decide(&mut self, me: Me, round: Round) -> Action {
        if self.should_declare(me, round) {
            return Action::Declare;
        }
        if let Some(action) = self.survive(me, round) {
            return action;
        }
        if self.knowledge.candidates().len() <= FEW {
            return self.go_to_guess(me, round);
        }
        if let Some(action) = self.at_berth(round) {
            return action;
        }
        self.explore(me, round)
    }

    /// A wrong declaration only tells the others where we were (Main 6.6).
    fn should_declare(&self, me: Me, round: Round) -> bool {
        let candidates = self.knowledge.candidates();
        candidates.contains(&me.at) && (candidates.len() <= FEW || round >= self.params.round_cap)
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
        from.distance(to) <= self.params.bombard_range && visible(&self.map, from, to, self.params.vision_range)
    }

    fn occupied(&self) -> BTreeSet<Cell> {
        self.rivals
            .values()
            .filter(|r| !r.sunk)
            .filter_map(|r| r.position)
            .collect()
    }

    fn sail(&mut self, me: Me, round: Round, goals: &[Cell]) -> Option<Action> {
        let blocked = self.occupied();
        let rock_cost = (me.hull > self.params.rock_damage()).then_some(ROCK_COST);
        self.navigator
            .next_step(&self.map, me.at, goals, round, &blocked, rock_cost)
            .map(|to| Action::Move { to })
    }

    /// Sails to the most believable cell.
    fn go_to_guess(&mut self, me: Me, round: Round) -> Action {
        let Some(goal) = self.knowledge.best_guess(me.at) else {
            return self.explore(me, round);
        };
        self.sail(me, round, &[goal]).unwrap_or(Action::Hold)
    }

    /// Goes to moor at the nearest Island we can still deal with.
    fn explore(&mut self, me: Me, round: Round) -> Action {
        let cap = self.params.round_cap;
        let nearest = self
            .islands
            .iter()
            .filter(|(_, island)| island.cooldown_until <= round)
            .filter_map(|(&id, island)| distance_in_time(island, me.at, round, cap).map(|distance| (distance, id)))
            .min();
        if let Some((_, id)) = nearest {
            let anchorages = self.islands.get(&id).map_or(Vec::new(), |i| i.anchorages.clone());
            if anchorages.contains(&me.at) {
                return Action::Moor { island: id };
            }
            if let Some(action) = self.sail(me, round, &anchorages) {
                return action;
            }
            // No way to get there at all: give this Island up.
            self.back_off(id, cap);
            return self.explore(me, round);
        }
        self.fallback(me, round)
    }

    /// Nothing to buy right now: walk to the most believable cell and try it.
    fn fallback(&mut self, me: Me, round: Round) -> Action {
        match self.knowledge.best_guess(me.at) {
            Some(goal) if goal != me.at => self.sail(me, round, &[goal]).unwrap_or(Action::Hold),
            Some(_) => Action::Declare,
            None => Action::Hold,
        }
    }

    fn back_off(&mut self, id: IslandId, until: Round) {
        if let Some(island) = self.islands.get_mut(&id) {
            island.cooldown_until = until;
        }
    }
}
