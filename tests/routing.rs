//! Routing (docs/routing, D74, mark 3): an apprentice behind
//! `Table::today()` lives exactly as one with no table, on spent seeds.
//! A table missing a route lives differently, so the check is not vacuous.

use apprentice::agent::Agent;
use apprentice::apprentice::{Apprentice, CryDrive, Drives, Modulation};
use apprentice::caregiver::{self, Arm};
use apprentice::episode::{After, Step, run_agent};
use apprentice::life::{self, Learner};
use apprentice::memory::{Memory, Recall};
use apprentice::mentor::{Foretell, Mentor, Teaching};
use apprentice::model::Rates;
use apprentice::neuromod::Sensitivity;
use apprentice::routing::{Region, Route, Table};
use apprentice::sim::Sim;

/// Spent seed (smoke range).
const SEED: u64 = 101;

fn learner(table: Option<Table>) -> Learner {
    learner_with(Drives::default(), table)
}

fn learner_with(drives: Drives, table: Option<Table>) -> Learner {
    let mind = Apprentice::with_model(
        drives,
        Memory::new(Rates::default(), Recall::default()),
        SEED,
    );
    match table {
        Some(t) => mind.routed(t),
        None => mind,
    }
}

/// A mentor that names and foretells, 600 steps: every step's position and
/// outcome, the map in use, and the final signals.
fn mentored(table: Option<Table>) -> String {
    let mut sim = Sim::new(life::bushes(), SEED).expect("room");
    let mut mind = learner(table);
    let teaching = Teaching {
        names: true,
        foretells: Foretell::Truly,
        ..Teaching::default()
    };
    let mut mentor = Mentor::new(teaching, SEED);
    let mut log = Vec::new();
    let mut watch = After(|_: &Learner, sim: &Sim, step: &Step| {
        log.push((sim.pos(), step.outcome));
    });
    run_agent(&mut sim, &mut mind, &mut [&mut mentor], 600, &mut watch);
    format!("{:?}", (log, mind.place(), mind.signals()))
}

/// A crying apprentice with an attentive caregiver, 1,500 steps: every
/// moment, the cries' learned worth and the final signals.
fn raised(table: Option<Table>) -> String {
    raised_with(Drives::default(), table)
}

fn raised_with(drives: Drives, table: Option<Table>) -> String {
    let mut mind = learner_with(drives, table).crying(CryDrive::default());
    let moments =
        caregiver::raise(&mut mind, life::bushes(), SEED, 1_500, Arm::Attentive).expect("room");
    format!("{:?}", (moments, mind.cry_worth(), mind.signals()))
}

#[test]
fn todays_table_changes_nothing_with_a_mentor() {
    assert_eq!(mentored(Some(Table::today())), mentored(None));
}

#[test]
fn todays_table_changes_nothing_with_a_caregiver() {
    assert_eq!(raised(Some(Table::today())), raised(None));
}

#[test]
fn a_missing_route_or_sleeping_region_changes_the_life() {
    let plain = raised(None);
    for table in [
        Table::today().without(Route::Values),
        Table::today().without(Route::Cry),
        Table::today().asleep(Region::Language),
    ] {
        // Language asleep shows only with a mentor; the rest in either life.
        let (with, without) = if table.is_awake(Region::Language) {
            (raised(Some(table)), plain.clone())
        } else {
            (mentored(Some(table)), mentored(None))
        };
        assert_ne!(with, without, "{table:?}");
    }
}

/// Neuromod routes (docs/neuromod-routes, D76, mark U3).
fn modulated(m: Modulation) -> Drives {
    Drives {
        modulation: Some(m),
        ..Drives::default()
    }
}

fn strong() -> Modulation {
    Modulation {
        valence: Sensitivity {
            alarm: 4.0,
            stress: 4.0,
            ..Sensitivity::default()
        },
        cry: Sensitivity {
            bonding: 4.0,
            stress: 4.0,
            ..Sensitivity::default()
        },
    }
}

#[test]
fn zero_sensitivities_change_nothing() {
    let zero = modulated(Modulation::default());
    assert_eq!(raised_with(zero, None), raised(None));
}

#[test]
fn modulation_behind_todays_table_changes_nothing() {
    let plain = raised(None);
    assert_eq!(
        raised_with(modulated(strong()), Some(Table::today())),
        plain
    );
    // Not vacuous: with the gain routes carried it differs.
    assert_ne!(raised_with(modulated(strong()), None), plain);
}
