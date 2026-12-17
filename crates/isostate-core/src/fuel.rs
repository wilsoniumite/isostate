//! Heat at the works when some fuels are short (docs/rules/fuel.md).

use serde::{Deserialize, Serialize};

mod fallback;
pub(crate) use fallback::{Market, substitute};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FuelParams {
    /// Burn the mix of fuels delivered to each works.
    pub ration: bool,
    /// Seek another fuel for unfilled heat orders in the same market.
    #[serde(skip_serializing_if = "is_false")]
    pub fallback: bool,
}

fn is_false(x: &bool) -> bool {
    !*x
}

impl crate::params::Rule for FuelParams {
    const SWITCH: Option<&'static str> = Some("ration");
}

impl FuelParams {
    /// Works burn the fuels they actually obtained. They place one order.
    pub fn game() -> Self {
        Self { ration: true, fallback: false }
    }
}

/// Change shares of heat ordered to shares of heat delivered. A works asked
/// for a share s of its heat from this fuel and can get fraction f of it.
/// The sum H of s*f over fuels already limits the output fraction to H or
/// less. Burning s*f/H of the heat actually needed therefore never takes
/// more than this fuel's allocation. If another input is short, leave the
/// same proportion of each delivery on the shelf.
pub(crate) fn delivered(shares: &mut [f64], fuels: &[usize], fill: &[f64], heat_fill: f64) {
    if heat_fill <= 0.0 {
        shares.fill(0.0);
        return;
    }
    for (share, &g) in shares.iter_mut().zip(fuels) {
        *share = *share * fill[g] / heat_fill;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_delivered_mix_supplies_exactly_the_heat_used() {
        // Heat in shares of the original request. The fuel list is deliberately
        // in a different order from the goods and omits the non-fuel.
        let fuels = [2, 0, 3];
        let wanted = [0.2, 0.5, 0.3];
        for fill in [[1.0; 4], [1.0, 1.0, 0.0, 0.25], [0.0; 4], [0.0, 0.0, 1e-14, 0.0]] {
            let available = |i: usize| wanted[i] * fill[fuels[i]];
            let h = (0..3).map(available).sum::<f64>();
            let mut got = wanted;
            delivered(&mut got, &fuels, &fill, h);
            for output in [h, 0.4 * h, 0.0] {
                let mut total = 0.0;
                for (i, share) in got.iter().enumerate() {
                    let burn = output * share;
                    assert!(burn >= 0.0 && burn <= available(i) * (1.0 + 1e-14));
                    total += burn;
                }
                assert!((total - output).abs() <= 1e-14 * output);
            }
        }
    }
}
