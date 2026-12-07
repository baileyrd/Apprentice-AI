//! Routing: one explicit table of who may send what to whom (docs/routing,
//! docs/brain § 2, D74).
//!
//! Each [`Route`] is one channel the apprentice already uses, named by its
//! sending and receiving [`Region`]. A [`Table`] says which routes carry and
//! which regions are awake; a route carries only when it is listed and both
//! its ends are awake. A route that does not carry delivers nothing: no
//! update downstream, or a neutral value for a read.
//!
//! [`Table::today`] lists every route the apprentice has, all awake, so an
//! apprentice behind it behaves exactly as one without it. Off by default:
//! `Apprentice` carries every route unless given a table.

/// Brain regions, by the names of docs/brain § Term to module. `Body` and
/// `Mentor` are outside the brain: the world's side of the agent port.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Region {
    Body,
    Mentor,
    Sensory,
    Hippocampus,
    Prefrontal,
    Language,
    Motor,
    Neuromod,
    Caregiver,
    /// The reward-gated fast learner (docs/mushroom, D86).
    Mushroom,
}

/// Every channel between regions in `src/apprentice.rs`, numbered as in
/// docs/routing § Today's routes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Route {
    /// 1. The view, into the world model.
    View,
    /// 2. A square's forecast, to learn how fast the world changes.
    ForecastToVolatility,
    /// 3. Energy, read as hunger.
    Hunger,
    /// 4. Surprise, to the broadcast signals.
    Surprise,
    /// 5. Hunger, as the need behind stress.
    Need,
    /// 6. The view, to check what told squares hold.
    ViewToWords,
    /// 7. A mentor's word, remembered against its square.
    Word,
    /// 8. A mentor's word, into the world model.
    WordToModel,
    /// 9. A told square's learned meaning, to the planner.
    Meaning,
    /// 10. Forecasts along each path, to the planner.
    ForecastToPlan,
    /// 11. Learned worths, hunger and novelty, to the planner.
    Values,
    /// 12. The body's needs, to the cry.
    Needs,
    /// 13. Each cry's learned worth and pull, to the planner.
    Cry,
    /// 14. Slept: replay and consolidate.
    Slept,
    /// 15. Fed at a square.
    Fed,
    /// 16. Energy felt after acting, to the worth of what was tried.
    Felt,
    /// 17. Reward (forecast error), to the broadcast signals.
    Reward,
    /// 18. Reward, to credit cries.
    RewardToCry,
    /// 19. A caregiver tended to it.
    Tended,
    /// Route 20: the broadcast signals, as a gain on learning valence
    /// (docs/neuromod-routes, on by default per D82).
    Gain,
    /// Route 21: the broadcast signals, as a gain on learning cry worth.
    GainToCry,
    /// Route 22: the view, to the mushroom (D86).
    ViewToMushroom,
    /// Route 23: reward, to the mushroom.
    RewardToMushroom,
    /// Route 24: the mushroom's approach drive for eating here, to the planner.
    Approach,
}

impl Route {
    /// Every route, in docs/routing order.
    pub const ALL: [Route; 24] = [
        Route::View,
        Route::ForecastToVolatility,
        Route::Hunger,
        Route::Surprise,
        Route::Need,
        Route::ViewToWords,
        Route::Word,
        Route::WordToModel,
        Route::Meaning,
        Route::ForecastToPlan,
        Route::Values,
        Route::Needs,
        Route::Cry,
        Route::Slept,
        Route::Fed,
        Route::Felt,
        Route::Reward,
        Route::RewardToCry,
        Route::Tended,
        Route::Gain,
        Route::GainToCry,
        Route::ViewToMushroom,
        Route::RewardToMushroom,
        Route::Approach,
    ];

    /// The routes of today's brain (docs/routing § Today's routes): every
    /// route. The gain routes went on by default (D82, D83); the
    /// mushroom's, felt-taught, went on by default (D94, D95).
    pub const TODAY: [Route; 24] = [
        Route::View,
        Route::ForecastToVolatility,
        Route::Hunger,
        Route::Surprise,
        Route::Need,
        Route::ViewToWords,
        Route::Word,
        Route::WordToModel,
        Route::Meaning,
        Route::ForecastToPlan,
        Route::Values,
        Route::Needs,
        Route::Cry,
        Route::Slept,
        Route::Fed,
        Route::Felt,
        Route::Reward,
        Route::RewardToCry,
        Route::Tended,
        Route::Gain,
        Route::GainToCry,
        Route::ViewToMushroom,
        Route::RewardToMushroom,
        Route::Approach,
    ];

    /// Sending and receiving region.
    pub const fn ends(self) -> (Region, Region) {
        use Region::*;
        match self {
            Route::View => (Body, Sensory),
            Route::ForecastToVolatility => (Sensory, Prefrontal),
            Route::Hunger => (Body, Prefrontal),
            Route::Surprise => (Sensory, Neuromod),
            Route::Need => (Prefrontal, Neuromod),
            Route::ViewToWords => (Body, Language),
            Route::Word => (Mentor, Language),
            Route::WordToModel => (Mentor, Sensory),
            Route::Meaning => (Language, Motor),
            Route::ForecastToPlan => (Sensory, Motor),
            Route::Values => (Prefrontal, Motor),
            Route::Needs => (Body, Caregiver),
            Route::Cry => (Caregiver, Motor),
            Route::Slept => (Body, Hippocampus),
            Route::Fed => (Body, Sensory),
            Route::Felt => (Body, Prefrontal),
            Route::Reward => (Prefrontal, Neuromod),
            Route::RewardToCry => (Prefrontal, Caregiver),
            Route::Tended => (Body, Neuromod),
            Route::Gain => (Neuromod, Prefrontal),
            Route::GainToCry => (Neuromod, Caregiver),
            Route::ViewToMushroom => (Body, Mushroom),
            Route::RewardToMushroom => (Neuromod, Mushroom),
            Route::Approach => (Mushroom, Motor),
        }
    }

    const fn bit(self) -> u32 {
        1 << self as u32
    }
}

impl Region {
    const fn bit(self) -> u16 {
        1 << self as u16
    }
}

/// Which routes carry and which regions are awake. Small and `Copy`: two
/// bit sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Table {
    routes: u32,
    awake: u16,
}

impl Table {
    /// Every route of today's apprentice, every region awake: behaves
    /// exactly as no table.
    pub fn today() -> Self {
        Self {
            routes: Route::TODAY.iter().fold(0, |m, r| m | r.bit()),
            awake: u16::MAX,
        }
    }

    /// The same table with `route`.
    pub fn with(self, route: Route) -> Self {
        Self {
            routes: self.routes | route.bit(),
            ..self
        }
    }

    /// The same table without `route`.
    pub fn without(self, route: Route) -> Self {
        Self {
            routes: self.routes & !route.bit(),
            ..self
        }
    }

    /// The same table with `region` asleep: no route to or from it carries.
    pub fn asleep(self, region: Region) -> Self {
        Self {
            awake: self.awake & !region.bit(),
            ..self
        }
    }

    /// Whether `region` is awake.
    pub fn is_awake(&self, region: Region) -> bool {
        self.awake & region.bit() != 0
    }

    /// Whether `route` carries: listed, and both its ends awake.
    pub fn carries(&self, route: Route) -> bool {
        let (from, to) = route.ends();
        self.routes & route.bit() != 0 && self.is_awake(from) && self.is_awake(to)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn today_carries_todays_routes_only() {
        let t = Table::today();
        for r in Route::ALL {
            assert_eq!(t.carries(r), Route::TODAY.contains(&r), "{r:?}");
        }
        assert!(t.carries(Route::Approach));
        assert!(!t.without(Route::Approach).carries(Route::Approach));
        let cut = t.without(Route::Gain);
        assert!(!cut.carries(Route::Gain));
        assert!(cut.with(Route::Gain).carries(Route::Gain));
    }

    #[test]
    fn a_removed_route_stops_alone() {
        let t = Table::today().without(Route::Fed);
        for r in Route::TODAY {
            assert_eq!(t.carries(r), r != Route::Fed, "{r:?}");
        }
    }

    #[test]
    fn a_sleeping_region_neither_sends_nor_receives() {
        let t = Table::today().asleep(Region::Neuromod);
        for r in Route::TODAY {
            let (from, to) = r.ends();
            let touches = from == Region::Neuromod || to == Region::Neuromod;
            assert_eq!(t.carries(r), !touches, "{r:?}");
        }
        assert!(!t.carries(Route::Surprise));
        assert!(t.carries(Route::View));
    }

    #[test]
    fn route_bits_are_distinct() {
        let all = Route::ALL.iter().fold(0u32, |m, r| {
            assert_eq!(m & r.bit(), 0, "{r:?}");
            m | r.bit()
        });
        assert_eq!(all.count_ones(), 24);
    }
}
