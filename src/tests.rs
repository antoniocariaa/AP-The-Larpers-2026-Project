//! The base Ship: the scenarios that need no talking and no tricks.

#[path = "../tests/common/mod.rs"]
pub(crate) mod common;

use clues::Clue;
use common::{sea, view};
use geometry::{Cell, Map, Terrain};
use messages::harness_prelude::Action;
use shared::{IslandId, Params, ShipId};
use views::Event;

use crate::brain::Brain;

pub(crate) const fn at(q: i32, r: i32) -> Cell {
    Cell { q, r }
}

pub(crate) fn brain(radius: u32) -> Brain<geometry::DefaultMap> {
    let params = Params::default().with_archipelago_radius(radius);
    let island = [(at(1, 0), Terrain::Island(IslandId(0)))];
    Brain::new(ShipId(0), &ShipId::ALL, params, sea(radius, &island), 7)
}

#[test]
fn an_island_answer_narrows_the_candidates() {
    let mut ship = brain(8);
    let before = ship.knowledge().candidates().len();
    let treasure = at(-3, 1);
    let answer = Clue::Within {
        centre: treasure,
        radius: 0,
    };
    ship.round_result(
        1,
        &[Event::Answered {
            island: IslandId(0),
            answer: islandtrait::island::IslandResponse::Respond(answer),
        }],
        &[],
        None,
    );
    assert!(before > 1);
    assert_eq!(ship.knowledge().candidates(), [treasure]);
}

#[test]
fn declares_when_standing_on_the_only_candidate() {
    let mut ship = brain(8);
    let treasure = at(-3, 1);
    ship.round_result(
        1,
        &[Event::Answered {
            island: IslandId(0),
            answer: islandtrait::island::IslandResponse::Respond(Clue::Within {
                centre: treasure,
                radius: 0,
            }),
        }],
        &[],
        None,
    );
    let (action, _) = ship.open_round(2, &view(treasure, 3, false, &[]));
    assert_eq!(action, Action::Declare);
}

#[test]
fn same_inputs_same_outputs() {
    let run = || {
        let mut ship = brain(10);
        (1..30)
            .map(|round| ship.open_round(round, &view(at(10, 0), 3, false, &[])))
            .collect::<Vec<_>>()
    };
    assert_eq!(run(), run());
}

#[test]
fn survives_a_huge_sea() {
    let started = std::time::Instant::now();
    let mut ship = brain(400);
    println!("welcome: {:?}", started.elapsed());
    let started = std::time::Instant::now();
    let (action, _) = ship.open_round(1, &view(at(400, 0), 3, false, &[]));
    println!("first round: {:?} -> {action:?}", started.elapsed());
    assert!(matches!(action, Action::Move { .. } | Action::Hold));
}

#[test]
fn wind_turns_one_step_at_a_time() {
    for seed in 0..50 {
        for round in 1..400 {
            let now = wind::wind_at(seed, round);
            assert!(
                now.relative_angle(wind::wind_at(seed, round + 1)) <= 1,
                "seed {seed} round {round}"
            );
        }
    }
}

#[test]
fn anchorages_keep_every_berth_with_clear_water_first() {
    let island = at(1, 0);
    let mut special = vec![(island, Terrain::Island(IslandId(0)))];
    // Rocks on three of the six berths.
    special.extend(island.neighbours().into_iter().take(3).map(|c| (c, Terrain::Rock)));
    let map = sea(8, &special);
    let islands = crate::islands::survey(&map);
    let kept = &islands[&IslandId(0)].anchorages;
    assert_eq!(kept.len(), 6);
    let clear_first = kept.iter().map(|&c| map.terrain(c) == Some(Terrain::Clear));
    assert!(clear_first.clone().take(3).all(|clear| clear));
    assert!(clear_first.skip(3).all(|clear| !clear));
}

#[test]
fn fights_back_when_there_is_no_way_out() {
    let params = Params::default().with_archipelago_radius(8);
    let mut ship = Brain::new(ShipId(0), &ShipId::ALL, params, sea(8, &[]), 7);
    ship.round_result(
        1,
        &[Event::Fired {
            by: ShipId(1),
            target: ShipId(0),
        }],
        &[],
        None,
    );
    // One hit from sinking, and the shooter is in a position to fire again whichever way we sail.
    let (action, _) = ship.open_round(2, &view(at(4, 0), 1, false, &[(1, at(5, 0))]));
    assert_eq!(action, Action::Bombard { target: ShipId(1) });
}
