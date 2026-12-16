//! The Larpers: an autonomous Ship that plays seriously.
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod brain;
mod islands;
mod knowledge;
mod navigation;
mod rivals;
#[cfg(test)]
mod tests;

use geometry::Map;
use messages::harness_prelude::ShipChannelManager;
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
        todo!()
    }
}
