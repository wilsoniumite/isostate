//! One state of the planet as the picture needs it: today, the end of an age, or whatever
//! the makers have on their bench. The rest of the ball does not care which.

use base::*;
use planet::{Climate, Glimpse, Net, Planet, Water};

pub(super) struct State<'a> {
    pub net: &'a Net,
    pub radius_km: f64,
    pub sea_m: f32,
    pub height: &'a [f32],
    pub flow: &'a [f32],
    /// Empty where the net of today has none; then [`State::old`] has them.
    pub plate: &'a [u8],
    pub ice: &'a [bool],
    pub swamp: &'a [bool],
    pub rock: &'a [RockId],
    pub warmer_c: f32,
    /// The finished planet, when it is today.
    pub today: Option<&'a Planet>,
    /// The planet and how many of its ages have passed.
    pub old: Option<(&'a Planet, usize)>,
}

impl<'a> State<'a> {
    pub fn of(planet: &'a Planet, age: Option<usize>) -> State<'a> {
        let radius_km = planet.settings.radius_km;
        if let Some((i, a)) = age.and_then(|i| planet.ages.get(i).map(|a| (i, a))) {
            return State {
                net: &planet.old_net,
                radius_km,
                sea_m: a.sea_m,
                height: &a.height,
                flow: &a.flow,
                plate: &a.plate,
                ice: &a.ice,
                swamp: &a.swamp,
                rock: &a.rock,
                warmer_c: a.warmer_c,
                today: None,
                old: Some((planet, i + 1)),
            };
        }
        State {
            net: &planet.net,
            radius_km,
            sea_m: 0.0,
            height: &planet.skin.height,
            flow: &planet.skin.flow,
            plate: &[],
            ice: &[],
            swamp: &[],
            rock: &planet.skin.rock,
            warmer_c: 0.0,
            today: Some(planet),
            old: Some((planet, planet.ages.len())),
        }
    }

    pub fn made(glimpse: &'a Glimpse, radius_km: f64) -> State<'a> {
        State {
            net: &glimpse.net,
            radius_km,
            sea_m: glimpse.sea_m,
            height: &glimpse.height,
            flow: &glimpse.flow,
            plate: &glimpse.plate,
            ice: &glimpse.ice,
            swamp: &[],
            rock: &[],
            warmer_c: 0.0,
            today: None,
            old: None,
        }
    }

    pub fn water(&self, p: usize) -> Water {
        match self.today {
            Some(planet) => planet.skin.water.get(p).copied().unwrap_or_default(),
            None if self.height[p] < self.sea_m => Water::Sea,
            None if self.ice.get(p) == Some(&true) => Water::Ice,
            None => Water::Dry,
        }
    }

    /// Metres above the sea of what one sees at a point: the ground, or the water over it.
    pub fn surface_m(&self, p: usize) -> f32 {
        match self.water(p) {
            Water::Sea => 0.0,
            Water::Lake(id) => self.today.and_then(|t| t.lakes.get(id)).map_or(self.height[p] - self.sea_m, |l| l.level_m.max(self.height[p])),
            Water::Dry | Water::Ice => (self.height[p] - self.sea_m).max(0.0),
        }
    }

    /// Warmth and rain of the twelve months.
    ///
    /// An age keeps no sky of its own, and neither does a planet on the bench. Theirs is
    /// drawn from what it follows most: the latitude, the height, and how warm the age was.
    pub fn sky(&self, p: usize) -> ([f32; 12], [f32; 12]) {
        if let Some(planet) = self.today {
            if let (Some(w), Some(r)) = (planet.skin.warmth.get(p), planet.skin.rain.get(p)) {
                return (w.map(|c| c as f32), r.map(|n| n as f32 * 4.0));
            }
        }
        let up = self.net.points[p].0[2].clamp(-1.0, 1.0);
        let high_km = ((self.height[p] - self.sea_m) / 1000.0).max(0.0);
        let mean = 27.0 - 47.0 * up * up + self.warmer_c - 6.5 * high_km;
        let swing = 16.0 * up;
        let lat = up.asin().to_degrees().abs();
        let year = step_between(&[(0.0, 2300.0), (10.0, 1900.0), (18.0, 900.0), (27.0, 230.0), (36.0, 450.0), (48.0, 850.0), (62.0, 550.0), (75.0, 280.0), (90.0, 150.0)], lat);
        let warmth = std::array::from_fn(|m| mean - swing * ((m as f32 - 0.5) / 12.0 * std::f32::consts::TAU).cos());
        (warmth, [year / 12.0; 12])
    }

    pub fn climate(&self, p: usize) -> Climate {
        let (warmth, rain) = self.sky(p);
        Climate::of(&warmth, &rain)
    }
}

/// A value between the two steps it lies between.
pub(super) fn step_between(steps: &[(f32, f32)], x: f32) -> f32 {
    let i = steps.partition_point(|s| s.0 <= x);
    if i == 0 { return steps[0].1; }
    if i == steps.len() { return steps[i - 1].1; }
    let (a, b) = (steps[i - 1], steps[i]);
    a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0).max(1e-6)
}
