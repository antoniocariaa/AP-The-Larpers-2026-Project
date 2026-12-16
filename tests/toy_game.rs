//! A whole game over the real channels against a tiny stand-in referee.

mod common;

use std::collections::BTreeMap;
use std::thread;

use clues::{Axis, Bound, Clue};
use common::{sea, view};
use geometry::{Cell, DefaultMap, Direction, Map, Terrain};
use islandtrait::island::IslandResponse;
use messages::harness_prelude::{
    Action, AdmiraltyMessageManager, AdmiraltyToShip, CommsOutcome, EndReason, ShipToAdmiralty,
    generate_all_channel_managers,
};
use shared::{IslandId, Params, ShipId, TurnToken};
use shiptrait::ship_trait::ShipTrait;
use the_larpers::TheLarpers;
use views::Event;

const COURSES: [Direction; 6] = [
    Direction::East,
    Direction::NorthEast,
    Direction::NorthWest,
    Direction::West,
    Direction::SouthWest,
    Direction::SouthEast,
];

#[test]
#[allow(clippy::too_many_lines)]
fn alone_on_the_sea_it_finds_the_treasure() {
    let radius = 8;
    let treasure = Cell { q: -3, r: 1 };
    let lands = [Cell { q: 3, r: -1 }, Cell { q: -2, r: 5 }, Cell { q: 1, r: -5 }];
    let special: Vec<(Cell, Terrain)> = (0u8..)
        .zip(lands)
        .map(|(i, c)| (c, Terrain::Island(IslandId(i))))
        .collect();
    // Three half-planes that together leave only the treasure.
    let clues = [
        Clue::HalfPlane {
            axis: Axis::Q,
            bound: Bound::AtMost(-3),
        },
        Clue::HalfPlane {
            axis: Axis::R,
            bound: Bound::AtMost(1),
        },
        Clue::HalfPlane {
            axis: Axis::S,
            bound: Bound::AtMost(2),
        },
    ];
    let map = sea(radius, &special);
    let params = Params::default().with_archipelago_radius(radius);
    let weather_seed = 3;

    let (mut admiralty, mut ships, _cartographer) = generate_all_channel_managers::<DefaultMap>(10);
    let channels = ships.remove(&ShipId(0)).expect("ship 0");
    let me = ShipId(0);
    let handle = thread::spawn(move || TheLarpers::new(channels).run());
    admiralty.send_to_ship(
        me,
        AdmiraltyToShip::Welcome {
            ship: me,
            roster: ShipId::ALL.to_vec(),
            params,
            map: map.clone(),
            weather_seed,
        },
    );

    let mut position = map.corners()[0];
    let mut berth: Option<IslandId> = None;
    let mut told = [false; 3];
    let mut won = None;
    for round in 1..=params.round_cap {
        admiralty.send_to_ship(
            me,
            AdmiraltyToShip::RoundOpen {
                round,
                deadline_ms: 2000,
                view: view(position, 3, berth.is_some(), &[]),
                token: TurnToken::new(u64::from(round)),
            },
        );
        let CommsOutcome::Success(Some(ShipToAdmiralty::Submit { action, outbox, .. })) =
            admiralty.receive_from_ship(me)
        else {
            panic!("no answer in round {round}");
        };
        assert!(outbox.len() <= 3);
        let mut events = BTreeMap::new();
        match action {
            Action::Move { to } => {
                let course = COURSES
                    .into_iter()
                    .find(|&d| position.neighbour(d) == to)
                    .expect("moves to a neighbour");
                assert!(map.is_water(to), "moved onto land");
                assert!(course.relative_angle(wind::wind_at(weather_seed, round)) != 3, "upwind");
                position = to;
                berth = None;
            }
            Action::Moor { island } => {
                let beside = position
                    .neighbours()
                    .iter()
                    .any(|&n| map.terrain(n) == Some(Terrain::Island(island)));
                assert!(beside, "moored away from the island");
                berth = Some(island);
                events.insert(0, Event::Moored { island });
            }
            Action::AskClue => {
                let island = berth.expect("asks only when moored");
                let i = usize::from(island.0);
                let answer = if told[i] {
                    IslandResponse::NothingMore
                } else {
                    told[i] = true;
                    IslandResponse::Respond(clues[i])
                };
                events.insert(0, Event::Answered { island, answer });
            }
            Action::Declare if position == treasure => won = Some(round),
            Action::Declare => {
                events.insert(
                    0,
                    Event::Declared {
                        ship: me,
                        cell: position,
                    },
                );
            }
            _ => {}
        }
        if won.is_some() {
            break;
        }
        admiralty.send_to_ship(
            me,
            AdmiraltyToShip::RoundResult {
                round,
                events: events.into_values().collect(),
                inbox: Vec::new(),
                rejected: None,
            },
        );
    }
    admiralty.send_to_ship(
        me,
        AdmiraltyToShip::GameOver {
            round: won.unwrap_or(params.round_cap),
            reason: EndReason::Declared,
            outcome: None,
        },
    );
    handle.join().expect("the ship thread returns");
    println!("won at round {won:?}");
    assert!(won.is_some(), "the Treasure was never declared");
}
