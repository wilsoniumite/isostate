use super::*;
use crate::tests::Small;

/// So many days after a day whose weekday is the first.
fn monday(week: i32) -> i32 { let day = week * 7; day - Day(day).of_week() }

#[test]
fn what_nobody_has_is_ordered_on_its_market_day() {
    let (mut small, good) = Small::with_days(1, 3);
    let mut p = small.plan(monday(10), 0);
    p.phase = Phase::Gathering;
    p.stages = vec![Stage { goods: vec![(good, 5.0)], weeks: 2.0, ..Stage::default() }].into();
    let sleeps = |small: &Small, p: &Project, weekday: i32| {
        let look = small.look(monday(10) + weekday);
        p.nap(&look).goes_on(&look, &Today::of(&look))
    };
    assert!(sleeps(&small, &p, 3), "as long as nobody knows that it lacks anything");
    p.why = Some(Said::new("building.stopped.no_good").with(Arg::Good(good)));
    assert!(!sleeps(&small, &p, 3));
    assert!(sleeps(&small, &p, 4), "and on other days there is still nothing to do");
}
