//! The Larpers: an autonomous Ship that plays seriously.
#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![deny(clippy::pedantic)]

mod brain;
mod islands;
mod knowledge;
mod navigation;
mod rivals;
#[cfg(test)]
mod tests;

use geometry::Map;
use logging::{Fields, LogContext, ShipRound, Source, info};
use messages::harness_prelude::{
    AdmiraltyToShip, CommsOutcome, ShipChannelManager, ShipMessageManager, ShipToAdmiralty,
};
use shiptrait::ship_trait::ShipTrait;

use crate::brain::Brain;

/// The Ship: a thin input/output shell around [`Brain`].
pub struct TheLarpers<T: Map + Clone + PartialEq + Send> {
    channels: ShipChannelManager<T>,
    brain: Option<Brain<T>>,
}

impl<T: Map + Clone + PartialEq + Send> ShipTrait<T> for TheLarpers<T> {
    fn new(channels: ShipChannelManager<T>) -> Self {
        Self { channels, brain: None }
    }

    /// Returns on `GameOver` or when the Admiralty disconnects.
    fn run(&mut self) {
        while let CommsOutcome::Success(Some(message)) = self.channels.receive_from_admiralty() {
            match message {
                AdmiraltyToShip::Welcome {
                    ship,
                    roster,
                    params,
                    map,
                    weather_seed,
                } => self.brain = Some(Brain::new(ship, &roster, params, map, weather_seed)),
                AdmiraltyToShip::RoundOpen { round, view, token, .. } => {
                    let Some(brain) = self.brain.as_mut() else { continue };
                    let span = ShipRound::new(brain.me(), round);
                    let _entered = span.enter();
                    let (action, outbox) = brain.open_round(round, &view);
                    let submit = ShipToAdmiralty::Submit {
                        round,
                        token,
                        action,
                        outbox,
                    };
                    // A full or closed channel only costs this round: never panic.
                    let _ = self.channels.send_to_admiralty(submit);
                }
                AdmiraltyToShip::RoundResult {
                    round,
                    events,
                    inbox,
                    rejected,
                } => {
                    if let Some(brain) = self.brain.as_mut() {
                        brain.round_result(round, &events, &inbox, rejected);
                    }
                }
                AdmiraltyToShip::GameOver { round, reason, .. } => {
                    if let Some(brain) = &self.brain {
                        let ctx = LogContext {
                            round: Some(round),
                            ship: Some(brain.me()),
                            ..LogContext::new(Source::Ship(brain.me()))
                        };
                        info(ctx, Fields::default(), format!("game over: {reason:?}"));
                    }
                    return;
                }
            }
        }
    }
}
