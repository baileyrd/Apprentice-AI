//! Black-box experience trials. Only the observer has phase labels and scores.
use crate::adaptation::{Change, Setup};
use crate::episode::{self, After, Port, Step};
use crate::metrics::{Metrics, Summary};
use crate::relearn;
use crate::sim::{Event, Sim};
use serde::Serialize;

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Scenario {
    Return,
    MovedFood,
}

#[derive(Serialize)]
pub struct Phase {
    pub name: &'static str,
    pub summary: Summary,
    pub first_meal_step: Option<usize>,
    /// True only after a full observation window without a meal.
    pub right_censored: bool,
}

#[derive(Default, Serialize)]
pub struct Trial {
    pub phases: Vec<Phase>,
    pub food_moved: Option<usize>,
    pub error: Option<String>,
}

impl Trial {
    fn observe<P: Port>(
        &mut self,
        name: &'static str,
        sim: &mut Sim,
        agent: &mut P,
        steps: usize,
    ) -> Result<(), String> {
        let mut metrics = Metrics::default();
        let mut first = None;
        let mut elapsed = 0;
        let mut watch = After(|_: &P, _: &Sim, step: &Step| {
            elapsed += 1;
            metrics.record(&step.outcome);
            if step.outcome.event == Event::Ate {
                first.get_or_insert(elapsed);
            }
        });
        let result = episode::run(sim, agent, &mut [], steps, &mut watch);
        self.phases.push(Phase {
            name,
            summary: metrics.summary(),
            first_meal_step: first,
            right_censored: result.is_ok() && first.is_none(),
        });
        result.map_err(|e| format!("{name}: {e}"))
    }
}

/// Launch a fresh independent controller on each factory call. The matched
/// control starts at the evaluation boundary with the same world RNG and body.
pub fn trial<P: Port>(
    scenario: Scenario,
    seed: u64,
    steps: usize,
    mut launch: impl FnMut() -> Result<P, String>,
) -> Trial {
    let mut trial = Trial::default();
    let mut run = || -> Result<(), String> {
        let config = Setup::for_change(Change::Food).config;
        let mut experienced = launch().map_err(|e| format!("training launch: {e}"))?;
        let mut world = match scenario {
            Scenario::Return => {
                let (mut a, mut b) = relearn::worlds(&config, seed).map_err(|e| e.to_string())?;
                trial.observe("first_a", &mut a, &mut experienced, steps)?;
                trial.observe("b", &mut b, &mut experienced, steps)?;
                a
            }
            Scenario::MovedFood => {
                let mut a = Sim::new(config, seed).map_err(|e| e.to_string())?;
                trial.observe("warmup", &mut a, &mut experienced, steps)?;
                let moved = a.move_food();
                trial.food_moved = Some(moved);
                if moved == 0 {
                    return Err("no food available to relocate".into());
                }
                a
            }
        };
        let mut control = world.clone();
        trial.observe("experienced", &mut world, &mut experienced, steps)?;
        drop(experienced);
        let mut fresh = launch().map_err(|e| format!("fresh launch: {e}"))?;
        trial.observe("fresh", &mut control, &mut fresh, steps)
    };
    trial.error = run().err();
    trial
}
