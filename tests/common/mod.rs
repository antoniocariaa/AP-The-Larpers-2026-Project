//! Small helpers: a test map and the view a Chart would send.

use std::collections::BTreeSet;

use geometry::{Cell, DefaultMap, Terrain};
use shared::ShipId;
use views::{KeyedSource, ShipStatus, ShipView};

/// A hexagonal sea, clear except for the cells listed in `special`.
pub fn sea(radius: u32, special: &[(Cell, Terrain)]) -> DefaultMap {
    let cells = Cell { q: 0, r: 0 }.disc(radius).map(|c| {
        let terrain = special.iter().find(|s| s.0 == c).map_or(Terrain::Clear, |s| s.1);
        (c, terrain)
    });
    DefaultMap::try_new(radius, cells).expect("valid test map")
}

#[derive(Debug)]
struct Positions([Option<Cell>; 6]);

impl KeyedSource for Positions {
    type Key = ShipId;
    type Value = Option<Cell>;

    fn iter(&self) -> Box<dyn Iterator<Item = (ShipId, &Option<Cell>)> + '_> {
        Box::new(ShipId::ALL.into_iter().zip(self.0.iter()))
    }

    fn get(&self, key: ShipId) -> &Option<Cell> {
        &self.0[usize::from(key.0)]
    }
}

/// The view of Ship 0, plus any rivals it can see.
pub fn view(position: Cell, hull: u32, moored: bool, rivals: &[(u8, Cell)]) -> ShipView {
    let mut seen = [None; 6];
    seen[0] = Some(position);
    for &(id, at) in rivals {
        seen[usize::from(id)] = Some(at);
    }
    ShipView {
        ship_position: Box::new(Positions(seen)),
        ship_status: ShipStatus::Afloat {
            position,
            hull,
            moored,
            ally: None,
            owned_clues: BTreeSet::new(),
        },
    }
}
