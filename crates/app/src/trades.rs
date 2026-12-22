//! Which sound the works of a good have. The scene says what the works in view make, by
//! number; `sound` does not know the goods; so the name is found here, from the goods'
//! families.

use base::GoodId;
use facts::Catalogue;
use std::collections::BTreeMap;

/// Every good by the name of its family: "metal", "cloth". The goods have the same numbers
/// on every planet, because gravity and air change recipes and not the list of goods.
pub fn by_good(all: &Catalogue) -> BTreeMap<GoodId, String> { all.goods.iter().map(|(id, good)| (id, good.family.clone())).collect() }
