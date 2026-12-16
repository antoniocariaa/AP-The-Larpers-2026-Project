//! How the Ship reacts: to danger, to its berth and to what happened in the round.

use geometry::Map;
use messages::harness_prelude::{Action, Delivered};
use shared::Round;
use views::{Event, Rejection};

use super::{Brain, Me};

impl<T: Map> Brain<T> {
    /// Run or fight when one more shot would sink us.
    pub(super) fn survive(&mut self, me: Me, round: Round) -> Option<Action> {
        todo!()
    }

    /// Moored: ask for a Clue when the Island is ready, otherwise wait.
    pub(super) fn at_berth(&self, round: Round) -> Option<Action> {
        todo!()
    }

    /// Updates the state with what happened in the round.
    pub fn round_result(&mut self, round: Round, events: &[Event], _inbox: &[Delivered], rejected: Option<Rejection>) {
        todo!()
    }
}
