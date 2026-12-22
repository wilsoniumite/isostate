//! Loess: the dust that wind lifts from bare gravel before the ice and from deserts, and
//! drops where grass holds it. The best soil there is for grain (design page 3).

use crate::sky::wind::Air;
use crate::work::Work;
use base::maths;
use rayon::prelude::*;

base::givens! { pub(crate) GIVENS:
    /// Dust laid down through the last cold spells where the air is full of it.
    DUST_M = 14.0, "m", Unchecked, "loess of the Rhine, Ukraine, Iowa and China, 5 to 100 m";
    /// How far dust travels before two thirds of it have fallen.
    DUST_KM = 45.0, "km", Unchecked, "thinning of loess away from its rivers";
}

/// Metres of loess at every point. Worked out from the marks of the ice and the sky alone,
/// so whoever wants to know later which loose ground is loess can ask again.
pub(crate) fn loess(work: &Work) -> Vec<f32> {
    let n = work.net.len();
    if work.iced.len() != n || work.rain.len() != n || work.warmth.len() != n || n == 0 {
        return vec![0.0; n];
    }
    let year = |p: usize| {
        let warm = work.warmth[p].iter().map(|c| *c as f64).sum::<f64>() / 12.0;
        let rain = work.rain[p].iter().map(|r| *r as f64).sum::<f64>();
        (warm, rain)
    };
    // Bare ground: where thin ice lay and its water spread gravel, and where it hardly rains.
    let bare: Vec<f32> = (0..n)
        .into_par_iter()
        .map(|p| {
            let up = work.height[p] - work.sea_m;
            if up <= 0.0 {
                return 0.0;
            }
            let (_, rain) = year(p);
            let from_ice = if work.iced[p] > 0.02 && up < 1500.0 { 0.9 * (1.0 - work.iced[p] as f64) } else { 0.0 };
            let from_desert = 0.35 * (1.0 - maths::ease(80.0, 220.0, rain));
            from_ice.max(from_desert) as f32
        })
        .collect();
    let air = Air::over(&work.net, work.settings.radius_km);
    let dusty = air.carry(&bare, DUST_KM.value);
    (0..n)
        .into_par_iter()
        .map(|p| {
            let up = work.height[p] - work.sea_m;
            if up <= 0.0 || work.iced[p] > 0.25 {
                return 0.0;
            }
            let (warm, rain) = year(p);
            // Grass holds the dust: too little rain and there is none, too much and there
            // are woods and the dust is washed away. High ground is blown clean.
            let grass = maths::ease(180.0, 350.0, rain) * (1.0 - maths::ease(900.0, 1500.0, rain)) * maths::ease(-6.0, 2.0, warm) * (1.0 - maths::ease(18.0, 24.0, warm));
            let low = 1.0 - maths::ease(600.0, 1500.0, up);
            (DUST_M.value * dusty[p] as f64 * grass * low) as f32
        })
        .collect()
}
