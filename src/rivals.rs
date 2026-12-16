//! What we know about the other five Ships.

use geometry::Cell;
use shared::Round;

/// One rival, built only from our views and events.
#[derive(Debug, Clone, Default)]
pub struct Rival {
    /// Where it is now, `None` when out of sight.
    pub position: Option<Cell>,
    /// It left the game.
    pub sunk: bool,
    /// Last round it fired on us.
    pub shot_us: Option<Round>,
}
