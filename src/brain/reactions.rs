//! How the Ship reacts: to danger, to its berth and to what happened in the round.

use geometry::{Cell, Map, Terrain};
use islandtrait::island::IslandResponse;
use logging::{Fields, warn};
use messages::harness_prelude::{Action, Delivered};
use shared::{IslandId, Round, ShipId};
use views::{Event, Rejection};

use super::{Brain, Me};
use crate::islands::Progress;

/// A rival that can shoot us now.
struct Threat {
    id: ShipId,
    at: Cell,
    /// It fired on us in the last two rounds.
    fired_first: bool,
}

impl<T: Map> Brain<T> {
    /// Run or fight when one more shot would sink us.
    pub(super) fn survive(&mut self, me: Me, round: Round) -> Option<Action> {
        if me.hull > self.params.bombard_damage {
            return None;
        }
        let threats: Vec<Threat> = self
            .foes()
            .filter(|&(_, at, _)| self.in_range(at, me.at))
            .map(|(id, at, r)| Threat {
                id,
                at,
                fired_first: r.shot_us.is_some_and(|s| s.saturating_add(2) >= round),
            })
            .collect();
        if threats.is_empty() {
            return None;
        }
        let blocked = self.occupied();
        let moves = self.navigator.legal_moves(&self.map, me.at, round, &blocked);
        let safe = moves
            .iter()
            .copied()
            .find(|&c| self.map.terrain(c) == Some(Terrain::Clear) && threats.iter().all(|t| !self.in_range(t.at, c)));
        if let Some(to) = safe {
            return Some(Action::Move { to });
        }
        // Fire back only at who fired first: peaceful neighbours stay peaceful.
        threats
            .iter()
            .find(|t| t.fired_first)
            .map(|t| Action::Bombard { target: t.id })
    }

    /// Moored: ask for a Clue when the Island is ready, otherwise wait.
    pub(super) fn at_berth(&self, round: Round) -> Option<Action> {
        let island = self.islands.get(&self.berth?)?;
        if island.progress == Progress::Done || island.cooldown_until > round {
            return None;
        }
        Some(if round >= island.ready_at {
            Action::AskClue
        } else {
            Action::Hold
        })
    }

    /// Updates the state with what happened in the round.
    pub fn round_result(&mut self, round: Round, events: &[Event], _inbox: &[Delivered], rejected: Option<Rejection>) {
        if let Some(reason) = rejected {
            self.rejected(round, reason);
        }
        for event in events {
            self.event(round, event);
        }
    }

    fn rejected(&mut self, round: Round, reason: Rejection) {
        warn(self.ctx(round), Fields::default(), format!("rejected: {reason:?}"));
        match (self.last_action, reason) {
            (Action::Moor { island }, Rejection::NoBerth | Rejection::IslandRefused) => {
                self.back_off(island, round.saturating_add(10));
            }
            (Action::AskClue, _) => self.berth = None,
            _ => {}
        }
    }

    fn event(&mut self, round: Round, event: &Event) {
        match event {
            Event::Moored { island } => self.berth = Some(*island),
            Event::Answered { island, answer } => self.answered(round, *island, answer),
            Event::Declared { cell, .. } => self.knowledge.rule_out(*cell),
            Event::Fired { by, target } if *target == self.id => {
                if let Some(rival) = self.rivals.get_mut(by) {
                    rival.shot_us = Some(round);
                }
            }
            Event::Sunk { ship, .. } => {
                if let Some(rival) = self.rivals.get_mut(ship) {
                    rival.sunk = true;
                }
            }
            _ => {}
        }
    }

    fn answered(&mut self, round: Round, id: IslandId, answer: &IslandResponse) {
        if let IslandResponse::Respond(clue) = answer {
            self.knowledge.learn_truth(*clue);
        }
        let crossing = self.params.archipelago_radius.saturating_mul(2);
        let Some(island) = self.islands.get_mut(&id) else {
            return;
        };
        let leave = match answer {
            IslandResponse::Respond(_) => {
                island.progress = Progress::Weak;
                island.ready_at = round.saturating_add(1);
                false
            }
            IslandResponse::NothingMore => {
                island.progress = Progress::Done;
                true
            }
            IslandResponse::Wait(rounds) => {
                island.ready_at = round.saturating_add((*rounds).max(1));
                *rounds > crossing
            }
            _ => true,
        };
        if leave {
            self.back_off(id, round.saturating_add(crossing));
        }
    }
}
