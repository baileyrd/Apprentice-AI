//! D176 H1: the watching clone learner changes no behaviour (D30).

use apprentice::apprentice::{Apprentice, Drives};
use apprentice::hippo::Hippo;
use apprentice::life::{self, Learner, Setting};
use apprentice::memory::{Memory, Recall};
use apprentice::model::Rates;

/// A pure watcher is judged against the prior off (the prior is on by default).
fn plain() -> Recall {
    Recall {
        clone_prior: None,
        ..Recall::default()
    }
}

fn live(watching: bool, seed: u64) -> (u32, u32, u32, u32) {
    let model = Memory::new(Rates::default(), plain());
    let mut mind: Learner = Apprentice::with_model(Drives::default(), model, seed);
    if watching {
        mind = mind.hippocampus(Hippo::new(seed));
    }
    let stay = life::live(&mut mind, life::bushes(), seed, 1_500).expect("a life");
    assert_eq!(mind.hippo().is_some(), watching);
    (stay.sleeps, stay.meals, stay.hopes, stay.futile)
}

#[test]
fn watching_changes_no_behaviour() {
    for seed in [101, 102] {
        assert_eq!(live(true, seed), live(false, seed), "seed {seed}");
    }
}

/// Counts the breaks in views it is told of.
#[derive(Default)]
struct Counting(u32);

impl apprentice::agent::Agent for Counting {
    fn act(&mut self, _: &apprentice::body::Observation) -> apprentice::body::Action {
        apprentice::body::Action::Rest
    }

    fn new_world(&mut self) {
        self.0 += 1;
    }
}

#[test]
fn only_a_newly_built_world_is_a_break() {
    use apprentice::episode::run_agent;
    use apprentice::sim::Sim;
    let mut agent = Counting::default();
    let mut sim = Sim::new(life::bushes(), 1).expect("world");
    run_agent(&mut sim, &mut agent, &mut [], 5, &mut ());
    run_agent(&mut sim, &mut agent, &mut [], 5, &mut ());
    assert_eq!(agent.0, 1, "a continued world is no break");
    let mut sim = Sim::new(life::bushes(), 2).expect("world");
    run_agent(&mut sim, &mut agent, &mut [], 5, &mut ());
    assert_eq!(agent.0, 2);
}

#[test]
fn a_break_drops_the_pending_forecast_and_keeps_what_was_learned() {
    use apprentice::agent::Agent;
    use apprentice::body::Observation;
    use apprentice::world::{Cell, Pos};
    let mut mind = Setting::from(plain()).mind(7).hippocampus(Hippo::new(7));
    let obs = Observation {
        view: [Cell::Empty; 9],
        energy: 50,
        offset: Pos { x: 0, y: 0 },
    };
    mind.act(&obs);
    mind.act(&obs);
    let (steps, size) = {
        let h = mind.hippo().expect("watching");
        (h.tally().steps, h.size())
    };
    assert_eq!(steps, 1);
    mind.new_world();
    mind.act(&obs);
    let h = mind.hippo().expect("watching");
    assert_eq!(
        h.tally().steps,
        1,
        "the first view of a new world is not scored"
    );
    assert!(h.size() >= size, "the clones keep what they learned");
}
