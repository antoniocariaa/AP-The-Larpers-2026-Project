//! Route planning under a changing wind: one greedy step at a time, with a memory of where we have been.

use std::collections::{BTreeMap, BTreeSet};

use geometry::{Cell, Direction, Map, Terrain};
use shared::{Round, Seed};

/// The six courses, in a fixed order.
const COURSES: [Direction; 6] = [
    Direction::East,
    Direction::NorthEast,
    Direction::NorthWest,
    Direction::West,
    Direction::SouthWest,
    Direction::SouthEast,
];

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
        Self {
            seed,
            visits: BTreeMap::new(),
            goals: Vec::new(),
        }
    }

    /// The cells next to `from` that the wind lets us enter in `round`: only the course straight into the wind is shut.
    fn open_neighbours(&self, from: Cell, round: Round) -> Vec<Cell> {
        let wind = wind::wind_at(self.seed, round);
        COURSES
            .into_iter()
            .filter(|course| course.relative_angle(wind) != 3)
            .map(|course| from.neighbour(course))
            .collect()
    }

    /// What it costs to step on `cell`: distance to the nearest goal, plus the times we stood there,
    /// plus the rock cost. `None` when we cannot enter it.
    fn cost<T: Map>(&self, map: &T, cell: Cell, goals: &[Cell], rock_cost: Option<u32>) -> Option<u32> {
        let rock = match map.terrain(cell)? {
            Terrain::Clear => 0,
            Terrain::Rock => rock_cost?,
            _ => return None,
        };
        let away = goals.iter().map(|&g| cell.distance(g)).min()?;
        let seen = self.visits.get(&cell).copied().unwrap_or(0);
        Some(away + seen + rock)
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
        if goals.contains(&from) {
            return None;
        }
        if self.goals != goals {
            self.goals = goals.to_vec();
            self.visits.clear();
        }
        *self.visits.entry(from).or_default() += 1;
        self.open_neighbours(from, round)
            .into_iter()
            .filter(|next| !blocked.contains(next))
            .filter_map(|next| Some((self.cost(map, next, goals, rock_cost)?, next)))
            .min()
            .map(|(_, cell)| cell)
    }

    /// Neighbouring water cells that can be entered in this round.
    pub fn legal_moves<T: Map>(&self, map: &T, from: Cell, round: Round, blocked: &BTreeSet<Cell>) -> Vec<Cell> {
        self.open_neighbours(from, round)
            .into_iter()
            .filter(|&c| map.is_water(c) && !blocked.contains(&c))
            .collect()
    }
}
