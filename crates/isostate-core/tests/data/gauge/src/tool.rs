//! A tool of the command line, for the gauge's test: its numbers are not the rules'.

const JOBS: f64 = 4.0; // a tool's

pub fn main_with_args(args: &[String]) -> Result<(), String> {
    let _ = (args, JOBS * 0.75);
    Ok(())
}
