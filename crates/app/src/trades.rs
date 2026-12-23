//! Which sound the works of a good have. The scene says what the works in view make, by
//! number; `sound` does not know the goods; so the name is found here, from the goods'
//! families and from whether they are dug.

use base::GoodId;
use facts::Catalogue;
use std::collections::BTreeMap;

/// Every good by its trade: "metal", "cloth", the name of its family; "mine" for what comes
/// out of the ground, except from a quarry; and "press" for what is of paper and is read. The goods have the same numbers on every
/// planet, because gravity and air change recipes and not the list of goods.
pub fn by_good(all: &Catalogue) -> BTreeMap<GoodId, String> {
    let mut of: BTreeMap<GoodId, String> = all.goods.iter().map(|(id, good)| (id, good.family.clone())).collect();
    let dug = all.recipes.iter().filter(|(_, r)| r.digs.is_some()).filter_map(|(_, r)| r.makes.first()).map(|m| m.0);
    let ores = all.goods.iter().filter(|(_, g)| g.family == "ore").map(|(id, _)| id);
    for good in dug.chain(ores).collect::<Vec<_>>() {
        if let Some(trade) = of.get_mut(&good) && trade != "stone" { *trade = "mine".to_string(); }
    }
    let read = all.find.want.get("news_company").and_then(|w| all.find.serves.get(*w)).into_iter().flatten();
    for good in read {
        if let Some(trade) = of.get_mut(good) && trade == "wood" { *trade = "press".to_string(); }
    }
    of
}
