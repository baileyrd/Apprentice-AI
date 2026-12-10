//! D176 H1: the watching clone learner changes no behaviour (D30).

use apprentice::apprentice::{Apprentice, Drives};
use apprentice::hippo::Hippo;
use apprentice::life::{self, Learner};
use apprentice::memory::{Memory, Recall};
use apprentice::model::Rates;

fn live(watching: bool, seed: u64) -> (u32, u32, u32, u32) {
    let model = Memory::new(Rates::default(), Recall::default());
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
