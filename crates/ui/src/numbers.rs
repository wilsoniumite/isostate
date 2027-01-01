//! Numbers as people write them: "£1.20", "12,400 t", "3.1%", "1.59 million".
//!
//! Three figures say all that a reader takes in. So a number shows its whole part when it
//! is large, and as many places after the point as make two or three figures when it is
//! small. The signs and the words round it come from the language's own file.

use crate::Words;
use crate::words::which_form;
use base::{Counted, Unit};

/// How a number is to be written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Write {
    Usual,
    /// By itself beside its name, on a card or in a list: "£61.3M", and never that it is by the year. The heading says so.
    Alone,
    /// Fits a narrow column: "£867k".
    Short,
    /// The figures alone.
    Bare,
    /// With so many places after the point, so that a row of them lines up.
    Places(usize),
}

impl Words {
    /// A number as people write it: "£1.20", "12,400 t", "3.1%", "1 in 2,000".
    pub fn number(&self, value: f64, unit: Unit) -> String { self.write(value, unit, Write::Usual) }
    /// The same where it stands by itself beside its name: "£61.3M", "0.05%".
    pub fn alone(&self, value: impl Counted, of: Unit) -> String { let (value, unit) = value.counted(of); self.write(value, unit, Write::Alone) }
    /// The same for a narrow place: "£867k", "24.3M".
    pub fn short(&self, value: impl Counted, of: Unit) -> String { let (value, unit) = value.counted(of); self.write(value, unit, Write::Short) }
    /// Without its unit.
    pub fn bare(&self, value: f64, unit: Unit) -> String { self.write(value, unit, Write::Bare) }
    /// With a plus or a minus before it, for what has changed: "+4%", "−£31".
    pub fn change(&self, value: f64, unit: Unit) -> String {
        let text = self.number(value, unit);
        if value > 0.0 && text.chars().any(|c| ('1'..='9').contains(&c)) { format!("+{text}") } else { text }
    }
    /// The same for a narrow place: "+1.2k t", "−£31M".
    pub fn short_change(&self, value: f64, unit: Unit) -> String {
        let text = self.short(value, unit);
        if value > 0.0 && text.chars().any(|c| ('1'..='9').contains(&c)) { format!("+{text}") } else { text }
    }
    /// As it stands beside a graph, where `step` is what lies between two such marks.
    ///
    /// Only the topmost says all of the unit.
    pub(crate) fn on_a_scale(&self, value: f64, unit: Unit, step: f64, topmost: bool) -> String {
        let (times, unit) = unit.written();
        let (value, step) = (value * times, step * times);
        let unit = if topmost { unit } else { on_the_axis(unit) };
        let step = if matches!(unit, Unit::Share | Unit::ShareAYear) { step * 100.0 } else { step };
        if value.abs() >= 10_000.0 {
            return self.short(value, unit);
        }
        let whole_after = |places: &usize| {
            let s = step * ten_to(*places);
            (s - s.round()).abs() < 1e-6 * s.abs().max(1.0)
        };
        let places = (0..6usize).find(whole_after).unwrap_or(2);
        // A pound and a half is £1.50 and never £1.5.
        let places = if places == 1 && is_money(unit) { 2 } else { places };
        self.write(value, unit, Write::Places(places))
    }

    pub(crate) fn write(&self, value: f64, unit: Unit, how: Write) -> String {
        if !value.is_finite() {
            return self.found("number.none", "–").to_string();
        }
        if unit == Unit::Year {
            return format!("{}", value.round() as i64);
        }
        let (times, unit) = unit.written();
        let value = value * times;
        let (size, unit_key) = in_its_measure(value.abs(), unit, how);
        let other = match how { Write::Short => ".short", Write::Alone => ".alone", _ => "" };
        let other = format!("{unit_key}{other}");
        let unit_key = if self.all.contains_key(&other) { &other } else { unit_key };
        let figures = match unit {
            Unit::Share | Unit::ShareAYear => {
                let hundred = size * 100.0;
                // One in ten thousand is worth saying; one in ten million is nobody.
                if matches!(how, Write::Usual | Write::Alone) && hundred > 0.0 && hundred < 0.01 {
                    return if value < 0.0 { "−<0.01%".to_string() } else { self.with_unit(unit_key, &format!("<{}", self.grouped("0.01")), size) };
                }
                if how == Write::Usual && hundred > 0.0 && hundred < 0.1 {
                    let one_in = self.found("number.one_in", "1 in {0}").replace("{0}", &self.grouped(&plain(two_figures(1.0 / size), 0)));
                    return if value < 0.0 { format!("−{one_in}") } else { one_in };
                }
                self.share(hundred, how)
            }
            _ if unit_key.starts_with("unit.pence") => trimmed(plain(size, if size >= 9.95 { 0 } else if size >= 0.95 { 1 } else { 2 })),
            _ => self.figures(size, unit, how),
        };
        let text = if how == Write::Bare {
            figures
        } else {
            self.with_unit(unit_key, &figures, size)
        };
        // A true minus, before the sign of the coin, and none before a nought.
        if value < 0.0 && text.chars().any(|c| ('1'..='9').contains(&c)) { format!("−{text}") } else { text }
    }

    fn share(&self, hundred: f64, how: Write) -> String {
        if let Write::Places(p) = how {
            return self.grouped(&plain(hundred, p));
        }
        if hundred > 0.0 && hundred < 0.1 {
            // In a column of them "1 in 5,200" has no room, and nobody can set it beside 3%.
            return if how == Write::Alone { self.grouped(&trimmed(plain(hundred, 2))) } else { format!("<{}", self.grouped("0.1")) };
        }
        // Not quite all is never written as all.
        if hundred < 100.0 && hundred >= 99.5 {
            return self.grouped(&plain((hundred * 10.0).floor() / 10.0, 1));
        }
        let places = if hundred < 9.95 { 1 } else { 0 };
        self.grouped(&trimmed(plain(hundred, places)))
    }

    fn figures(&self, size: f64, unit: Unit, how: Write) -> String {
        if let Write::Places(p) = how {
            return self.grouped(&plain(size, p));
        }
        let large = |by: f64, key: &str, usual: &str| {
            let n = size / by;
            let places = if n >= 99.95 { 0 } else if n >= 9.995 { 1 } else { 2 };
            self.found(key, usual).replace("{0}", &self.grouped(&trimmed(plain(n, places))))
        };
        if matches!(how, Write::Short | Write::Alone) {
            if size >= 999_500_000.0 { return large(1e9, "number.b", "{0}bn"); }
            if size >= 999_500.0 { return large(1e6, "number.m", "{0}M"); }
            if size >= 9_999.5 && how == Write::Short { return large(1e3, "number.k", "{0}k"); }
        } else {
            if size >= 1e9 { return large(1e9, "number.billion", "{0} billion"); }
            if size >= 1e6 { return large(1e6, "number.million", "{0} million"); }
        }
        let text = if size == 0.0 {
            "0".to_string()
        } else if is_money(unit) {
            if size >= 99.995 || (size.fract() == 0.0 && unit == Unit::Pounds && size >= 10.0) { plain(size, 0) }
            else if size >= 0.0995 { plain(size, 2) }
            else { trimmed(plain(size, places_for_two(size))) }
        } else if unit == Unit::Degrees {
            plain(size, 0)
        } else if unit == Unit::Count {
            if size >= 9.95 || (size - size.round()).abs() < 0.05 { plain(size, 0) } else { plain(size, 1) }
        } else if size >= 99.5 {
            plain(size, 0)
        } else if size >= 9.95 {
            // A day of ten hours and a half is no day of ten.
            trimmed(plain(size, if matches!(unit, Unit::Ratio | Unit::Hours) { 1 } else { 0 }))
        } else if size >= 0.995 {
            trimmed(plain(size, if unit == Unit::Ratio { 2 } else { 1 }))
        } else {
            trimmed(plain(size, places_for_two(size)))
        };
        self.grouped(&text)
    }

    /// Puts the language's own signs into a number written with a point: "12400.5" becomes
    /// "12,400.5".
    fn grouped(&self, text: &str) -> String {
        let (whole, part) = text.split_once('.').unwrap_or((text, ""));
        let comma = self.found("number.comma", ",");
        let mut out = String::with_capacity(text.len() + 4);
        for (i, c) in whole.chars().enumerate() {
            if i > 0 && (whole.len() - i) % 3 == 0 {
                out.push_str(comma);
            }
            out.push(c);
        }
        if !part.is_empty() {
            out.push_str(self.found("number.point", "."));
            out.push_str(part);
        }
        out
    }

    /// "{0} {0|week|weeks}" with the figures put in.
    fn with_unit(&self, key: &str, figures: &str, size: f64) -> String {
        let Some(phrase) = self.all.get(key) else { return figures.to_string() };
        let mut out = String::with_capacity(phrase.len() + figures.len());
        let mut rest = phrase.as_str();
        while let Some(open) = rest.find('{') {
            let Some(long) = rest[open..].find('}') else { break };
            out.push_str(&rest[..open]);
            match rest[open + 1..open + long].split_once('|') {
                None => out.push_str(figures),
                Some((_, forms)) => {
                    let forms: Vec<&str> = forms.split('|').collect();
                    let shown = if figures == "1" { 1.0 } else if size == 1.0 { 2.0 } else { size };
                    out.push_str(forms[which_form(shown, forms.len())]);
                }
            }
            rest = &rest[open + long + 1..];
        }
        out.push_str(rest);
        out
    }

    fn found<'a>(&'a self, key: &str, usual: &'a str) -> &'a str { self.all.get(key).map_or(usual, String::as_str) }
}

fn is_money(unit: Unit) -> bool {
    matches!(
        unit,
        Unit::Pounds | Unit::PoundsAYear | Unit::PoundsEach | Unit::PoundsATonneKm | Unit::PoundsATonne | Unit::PoundsACubicMetre | Unit::PoundsAThousandCubicMetres | Unit::PoundsAnHour | Unit::PoundsAHead | Unit::PoundsAHectare | Unit::PoundsASquareKm
    )
}

/// A pinch of saffron is written in grams and a power station in megawatts.
fn in_its_measure(size: f64, unit: Unit, how: Write) -> (f64, &'static str) {
    let plainly = matches!(how, Write::Places(_) | Write::Bare);
    match unit {
        Unit::PoundsAnHour if !plainly && size > 0.0 && size < 0.0995 => (size * 100.0, "unit.pence_an_hour"),
        Unit::TonnesAYear if !plainly && size > 0.0 && size < 0.95 => (size * 1e3, "unit.kilograms_a_year"),
        Unit::Tonnes if !plainly && size > 0.0 && size < 0.000_95 => (size * 1e6, "unit.grams"),
        Unit::Tonnes if !plainly && size > 0.0 && size < 0.95 => (size * 1e3, "unit.kilograms"),
        Unit::Kilometres if !plainly && size > 0.0 && size < 0.95 => (size * 1e3, "unit.metres"),
        Unit::Kilowatts if !plainly && size >= 999_500.0 => (size / 1e6, "unit.gigawatts"),
        Unit::Kilowatts if !plainly && size >= 999.5 => (size / 1e3, "unit.megawatts"),
        _ => (size, unit_key(unit)),
    }
}

fn unit_key(unit: Unit) -> &'static str {
    match unit {
        Unit::Count => "unit.count",
        Unit::Pounds => "unit.pounds",
        Unit::PoundsAYear => "unit.pounds_a_year",
        Unit::PoundsEach => "unit.pounds_each",
        Unit::PoundsATonneKm => "unit.pounds_a_tonne_km",
        Unit::Share => "unit.share",
        Unit::ShareAYear => "unit.share_a_year",
        Unit::Ratio => "unit.ratio",
        Unit::Tonnes => "unit.tonnes",
        Unit::OfGood => "unit.of_good",
        Unit::OfGoodAYear => "unit.of_good_a_year",
        Unit::Hours => "unit.hours",
        Unit::HoursOfWork => "unit.hours_of_work",
        Unit::Metres => "unit.metres",
        Unit::Kilometres => "unit.kilometres",
        Unit::Hectares => "unit.hectares",
        Unit::SquareKm => "unit.square_km",
        Unit::PerSquareKm => "unit.per_square_km",
        Unit::PerHead => "unit.per_head",
        Unit::PerHectare => "unit.per_hectare",
        Unit::CubicMetres | Unit::ThousandCubicMetres => "unit.cubic_metres",
        Unit::CubicMetresASecond => "unit.cubic_metres_a_second",
        Unit::Degrees => "unit.degrees",
        Unit::Millimetres => "unit.millimetres",
        Unit::Days => "unit.days",
        Unit::Weeks => "unit.weeks",
        Unit::Years => "unit.years",
        Unit::Year => "unit.year",
        Unit::Kilowatts => "unit.kilowatts",
        Unit::TonnesAYear => "unit.tonnes_a_year",
        Unit::CubicMetresAYear | Unit::ThousandCubicMetresAYear => "unit.cubic_metres_a_year",
        Unit::PoundsATonne => "unit.pounds_a_tonne",
        Unit::PoundsACubicMetre => "unit.pounds_a_cubic_metre",
        Unit::PoundsAThousandCubicMetres => "unit.pounds_a_thousand_cubic_metres",
        Unit::PoundsAnHour => "unit.pounds_an_hour",
        Unit::PoundsAHead => "unit.pounds_a_head",
        Unit::PoundsAHectare => "unit.pounds_a_hectare",
        Unit::PoundsASquareKm => "unit.pounds_a_square_km",
    }
}

/// What a number beside a graph is written with: the pounds and the tonnes, but not "a year"
/// and "an hour" on every one of them.
fn on_the_axis(unit: Unit) -> Unit {
    match unit {
        Unit::PoundsAYear | Unit::PoundsEach | Unit::PoundsATonne | Unit::PoundsACubicMetre | Unit::PoundsAThousandCubicMetres | Unit::PoundsAnHour | Unit::PoundsATonneKm | Unit::PoundsAHead | Unit::PoundsAHectare | Unit::PoundsASquareKm => Unit::Pounds,
        Unit::TonnesAYear => Unit::Tonnes,
        Unit::CubicMetresAYear => Unit::CubicMetres,
        Unit::OfGoodAYear => Unit::OfGood,
        Unit::ShareAYear => Unit::Share,
        Unit::PerHead | Unit::PerHectare | Unit::PerSquareKm | Unit::Years | Unit::Weeks | Unit::Days => Unit::OfGood,
        unit => unit,
    }
}

fn ten_to(places: usize) -> f64 { (0..places).fold(1.0, |t, _| t * 10.0) }

fn plain(value: f64, places: usize) -> String { format!("{value:.places$}") }

/// "3.0" is written "3".
fn trimmed(text: String) -> String {
    if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_string() } else { text }
}

/// How many places after the point show two figures of a number below one.
fn places_for_two(size: f64) -> usize {
    let mut places = 2;
    let mut s = size;
    while s < 0.1 && places < 9 {
        s *= 10.0;
        places += 1;
    }
    places
}

/// 2,043 is written 2,000 where only its size matters.
fn two_figures(value: f64) -> f64 {
    let mut by = 1.0;
    while value / by >= 100.0 {
        by *= 10.0;
    }
    (value / by).round() * by
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_share_has_room_in_a_column() {
        let words = Words::default();
        assert_eq!(words.number(1.0 / 5200.0, Unit::Share), "1 in 5,200");
        assert_eq!(words.alone(1.0 / 5200.0, Unit::Share), "0.02");
        assert_eq!(words.alone(-1.0 / 5200.0, Unit::Share), "−0.02");
    }

    #[test]
    fn gas_is_counted_by_the_thousand() {
        let words = Words::default();
        assert_eq!(words.short(19_000.0, Unit::ThousandCubicMetresAYear), words.short(19_000_000.0, Unit::CubicMetresAYear));
        assert_eq!(words.on_a_scale(5.0, Unit::ThousandCubicMetres, 5.0, false), "5,000");
    }
}
