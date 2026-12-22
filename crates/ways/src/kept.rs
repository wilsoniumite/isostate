//! How the course of a way is kept: each spot by its step from the one before, each height
//! by its rise, both in whole centimetres. A region has some hundred thousand such spots,
//! they are kept every year, and written so they take a third of the room.

use base::*;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A height as it is kept, so that a way read back is the very same way.
pub(crate) fn in_cm(metres: f64) -> f32 {
    from_cm(libm_round(metres * 100.0) as i32)
}

fn from_cm(cm: i32) -> f32 {
    (cm as f64 / 100.0) as f32
}

fn libm_round(x: f64) -> f64 {
    // Half goes up, on every machine.
    (x + 0.5).floor()
}

pub(crate) mod line {
    use super::*;

    pub fn serialize<S: Serializer>(line: &Line, to: S) -> Result<S::Ok, S::Error> {
        let mut last = Spot::default();
        let steps: Vec<(i32, i32)> = line
            .0
            .iter()
            .map(|s| {
                let step = (s.x.wrapping_sub(last.x), s.y.wrapping_sub(last.y));
                last = *s;
                step
            })
            .collect();
        steps.serialize(to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Line, D::Error> {
        let mut last = Spot::default();
        let steps: Vec<(i32, i32)> = Vec::deserialize(from)?;
        Ok(Line(
            steps
                .into_iter()
                .map(|(x, y)| {
                    last = Spot::new(last.x.wrapping_add(x), last.y.wrapping_add(y));
                    last
                })
                .collect(),
        ))
    }
}

pub(crate) mod levels {
    use super::*;

    pub fn serialize<S: Serializer>(levels: &[f32], to: S) -> Result<S::Ok, S::Error> {
        let mut last = 0i32;
        let steps: Vec<i32> = levels
            .iter()
            .map(|z| {
                let cm = libm_round(*z as f64 * 100.0) as i32;
                let step = cm.wrapping_sub(last);
                last = cm;
                step
            })
            .collect();
        steps.serialize(to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<f32>, D::Error> {
        let mut last = 0i32;
        let steps: Vec<i32> = Vec::deserialize(from)?;
        Ok(steps
            .into_iter()
            .map(|step| {
                last = last.wrapping_add(step);
                from_cm(last)
            })
            .collect())
    }
}
