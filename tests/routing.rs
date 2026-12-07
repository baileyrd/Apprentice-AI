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
use apprentice::mushroom::{Teach, Wiring};
use apprentice::neuromod::Sensitivity;
use apprentice::routing::{Region, Route, Table};
use apprentice::sim::Sim;
use apprentice::staging::{Rule, Stages};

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
    mentored_mind(learner(table))
}

fn mentored_mind(mut mind: Learner) -> String {
    let mut sim = Sim::new(life::bushes(), SEED).expect("room");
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
    raised_mind(learner_with(drives, table))
}

fn raised_mind(mind: Learner) -> String {
    let mut mind = mind.crying(CryDrive::default());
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

/// Neuromod routes (docs/neuromod-routes, D76, mark U3; on by default, D82).
fn modulated(m: Option<Modulation>) -> Drives {
    Drives {
        modulation: m,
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

/// Today's table without the two gain routes (D83).
fn ungained() -> Table {
    Table::today()
        .without(Route::Gain)
        .without(Route::GainToCry)
}

#[test]
fn zero_sensitivities_change_nothing() {
    let zero = modulated(Some(Modulation::default()));
    assert_eq!(raised_with(zero, None), raised_with(modulated(None), None));
}

#[test]
fn modulation_without_the_gain_routes_changes_nothing() {
    let plain = raised_with(modulated(None), None);
    assert_eq!(
        raised_with(modulated(Some(strong())), Some(ungained())),
        plain
    );
    // Not vacuous: with the gain routes carried it differs.
    assert_ne!(raised_with(modulated(Some(strong())), None), plain);
}

#[test]
fn the_default_lives_as_the_tuned_modulation() {
    let tuned = modulated(Some(Modulation::TUNED));
    assert_eq!(raised(None), raised_with(tuned, None));
    assert_ne!(raised(None), raised_with(modulated(None), None));
}

/// Staged waking (docs/routing § Staged waking, D85, mark 3): every stage
/// awake from birth lives exactly as no staging, with or without a table;
/// staged from birth lives differently.
#[test]
fn always_awake_stages_change_nothing() {
    let always = || Stages::always(Rule::default());
    let plain_m = mentored(None);
    let plain_r = raised(None);
    for table in [None, Some(Table::today())] {
        assert_eq!(mentored_mind(learner(table).staged(always())), plain_m);
        assert_eq!(raised_mind(learner(table).staged(always())), plain_r);
    }
    let born = || learner(None).staged(Stages::new(Rule::default()));
    assert_ne!(mentored_mind(born()), plain_m);
    assert_ne!(raised_mind(born()), plain_r);
}

/// Mushroom route (docs/routing § Mushroom route, D86, mark 3). Since D94
/// the default apprentice carries a felt-taught mushroom, so "plain" names
/// one without.
fn plain() -> Learner {
    learner(None).without_mushroom()
}

fn shroomed(table: Option<Table>, weight: f64) -> Learner {
    learner(table).mushroom(Wiring {
        weight,
        ..Wiring::new(SEED)
    })
}

/// Today's table without the three mushroom routes: today's before D95.
fn unshroomed() -> Table {
    Table::today()
        .without(Route::ViewToMushroom)
        .without(Route::RewardToMushroom)
        .without(Route::Approach)
}

#[test]
fn a_mushroom_behind_a_table_without_its_routes_changes_nothing() {
    let cut = Some(unshroomed());
    assert_eq!(mentored_mind(shroomed(cut, 1.0)), mentored_mind(plain()));
    assert_eq!(raised_mind(shroomed(cut, 1.0)), raised_mind(plain()));
}

#[test]
fn a_carried_mushroom_changes_the_life() {
    let plain = mentored_mind(plain());
    assert_ne!(mentored_mind(shroomed(None, 1.0)), plain);
    assert_ne!(mentored_mind(shroomed(Some(Table::today()), 1.0)), plain);
}

#[test]
fn a_mushroom_of_weight_zero_acts_as_none() {
    assert_eq!(mentored_mind(shroomed(None, 0.0)), mentored_mind(plain()));
    assert_eq!(raised_mind(shroomed(None, 0.0)), raised_mind(plain()));
}

/// Teaching from felt (docs/mushroom-felt, D87, step 1 mark 4).
fn felt(table: Option<Table>) -> Learner {
    learner(table).mushroom(Wiring {
        teach: Teach::Felt,
        ..Wiring::new(SEED)
    })
}

#[test]
fn a_felt_mushroom_behind_a_table_without_its_routes_changes_nothing() {
    let cut = Some(unshroomed());
    assert_eq!(mentored_mind(felt(cut)), mentored_mind(plain()));
    assert_eq!(raised_mind(felt(cut)), raised_mind(plain()));
}

#[test]
fn a_carried_felt_mushroom_changes_the_life() {
    let plain = mentored_mind(plain());
    assert_ne!(mentored_mind(felt(None)), plain);
    assert_ne!(mentored_mind(felt(Some(Table::today()))), plain);
}

/// D94, D95: the default apprentice is the felt-taught arm, and lives
/// behind today's table as with no table.
#[test]
fn the_default_carries_the_felt_mushroom_behind_todays_table() {
    let default = mentored(None);
    assert_eq!(mentored_mind(felt(None)), default);
    assert_eq!(mentored(Some(Table::today())), default);
    assert_eq!(raised(Some(Table::today())), raised(None));
    assert_eq!(raised_mind(felt(None)), raised(None));
}
