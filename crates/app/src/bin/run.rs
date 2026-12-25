//! `iso-run`: the game without a person. Everything it can do stands under `app::alone`.

use std::process::ExitCode;

#[cfg(not(plain_memory))]
#[global_allocator]
static MEMORY: app::memory::Memory = app::memory::Memory;

fn main() -> ExitCode { app::alone::main(std::env::args().skip(1).collect()) }
