//! What marks a town out: its church, the cross or the hall in its market
//! place, its station once the railway comes, a lighthouse at a harbour, and
//! the quays, docks and terminals its harbour trust builds.

pub mod campus;
mod church;
mod lighthouse;
mod market;
mod quay;
mod station;

pub use church::{church, Church};
pub use lighthouse::lighthouse;
pub use market::{market_cross, market_hall};
pub use quay::quay;
pub use station::station;
