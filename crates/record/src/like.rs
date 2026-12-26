//! Which of our lines shows the same as a series of FRED, the public collection of the Federal Reserve Bank of St. Louis.
//! The one table there is of that. A line that has only a cousin there is not in it. Every series was looked up on
//! 26 December 2026, by its number and its title (fred.stlouisfed.org/series/GDP and so on).
//!
//! The words file says under `like.` and the name of the line how ours differs, where it does. The game opens no page
//! there and fetches nothing.

use crate::MeasureId;

/// By the name of our line.
const LIKE: &[(&str, &[&str])] = &[
    // Output and income
    ("output", &["GDP"]),
    ("output_steady", &["GDPC1"]),
    ("output_head", &["A939RC0Q052SBEA"]),
    ("output_head_steady", &["A939RX0Q048SBEA"]),
    ("wages_share", &["W270RE1A156NBEA"]),
    ("families_get", &["DSPI"]),
    ("saving", &["PMSAVE"]),
    ("saving_rate", &["PSAVERT"]),
    ("unequal_income", &["SIPOVGINIUSA"]),
    // Prices
    ("price_level", &["CPIAUCSL"]),
    ("deflator", &["GDPDEF"]),
    // Work
    ("at_work", &["CE16OV"]),
    ("without_work", &["UNEMPLOY"]),
    ("without_work_share", &["UNRATE"]),
    ("wage", &["CES0500000003"]),
    ("work_hours", &["AVHWPEUSA065NRUG"]),
    ("hours_worked", &["B4701C0A222NBEA"]),
    ("output_hour", &["OPHNFB"]),
    // Money and banks
    ("money_base", &["BOGMBASE"]),
    ("money_ready", &["M1SL"]),
    ("money_all", &["M2SL"]),
    ("turns_output", &["M1V", "M2V"]),
    ("deposits", &["DPSACBW027SBOG"]),
    ("lent", &["TOTLL"]),
    ("loans_deposits", &["DDSI04USA156NWDB"]),
    ("loan_rate", &["MPRIME"]),
    ("savings_rate", &["SNDR"]),
    ("bank_own", &["RALACBW027SBOG"]),
    ("debt_all", &["TCMDODNS"]),
    // The state
    ("taxes", &["W006RC1Q027SBEA"]),
    ("state_spends", &["FGEXPND"]),
    ("state_owes", &["GFDEBTN"]),
    ("state_debt_share", &["GFDEGDQ188S"]),
    // People
    ("all_people", &["POPTHM"]),
    ("growth", &["SPPOPGROWUSA"]),
    ("born_to", &["SPDYNTFRTINUSA"]),
    ("lives_to", &["SPDYNLE00INUSA"]),
    ("children", &["SPPOP0014TOZSUSA"]),
    ("old", &["SPPOP65UPTOZSUSA"]),
    // Building
    ("investment", &["GPDI"]),
    ("investment_share", &["A006RE1Q156NBEA"]),
    ("homes_begun", &["HOUST"]),
    ("own_roof", &["RHORUSQ156N"]),
    ("in_use", &["TCU"]),
];

/// The series that show the same as a line of ours. None where there is no such series, or only one of something like it.
pub fn like(measure: MeasureId) -> Option<&'static [&'static str]> {
    let key = measure.measure().key;
    LIKE.iter().find(|l| l.0 == key).map(|l| l.1)
}
