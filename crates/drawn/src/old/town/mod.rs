//! What marks a town out: its church, the cross or the hall in its market
//! place, its station once the railway comes, a lighthouse at a harbour, and
//! the quays, docks and terminals its harbour trust builds.

pub mod campus;
pub(crate) mod church;
pub(crate) mod lighthouse;
pub(crate) mod market;
pub(crate) mod quay;
pub(crate) mod station;

pub use church::{church, Church};
pub use lighthouse::lighthouse;
pub use market::{market_cross, market_hall};
pub use quay::quay;
pub use station::station;
