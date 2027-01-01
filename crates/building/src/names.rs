//! The few things built that design page 8 names itself, because a way has to end in
//! something: found once by their keys, each possibly missing.

use base::BuildId;
use facts::Catalogue;

#[derive(Clone, Copy, Debug, Default)]
pub struct Named {
    pub station: Option<BuildId>,
    pub goods_yard: Option<BuildId>,
    /// For ships, and for the boats of a canal or a river.
    pub quay: Option<BuildId>,
    pub wharf: Option<BuildId>,
    pub dock: Option<BuildId>,
    pub container_port: Option<BuildId>,
    pub cliff_crane: Option<BuildId>,
    pub airfield: Option<BuildId>,
    pub reservoir: Option<BuildId>,
    pub borehole: Option<BuildId>,
    /// Barns and byres. They stand on the farms they belong to, one here and one there, on ground
    /// that is a farm's already, and never all in one yard outside the town.
    pub farmyard: Option<BuildId>,
    /// The beach from which the fishers of a town go out.
    pub landing: Option<BuildId>,
}

/// Is this something of which ways are made, or with which they end? Whatever a kind of way
/// names, that at every height it is written for, and the few things above.
pub fn of_ways(all: &Catalogue, build: BuildId) -> bool {
    let named = all.way_kinds.rows().iter().flat_map(|k| k.metre.iter().map(|m| m.0).chain(k.wider.iter().copied()).chain([k.bridge, k.viaduct, k.tunnel, k.lock, k.ferry, k.rope].into_iter().flatten()));
    Named::of(all).all().contains(&Some(build)) || named.into_iter().any(|b| b == build || cost::heights(all, b).contains(&build))
}

/// Or something that is laid in the streets for whoever sells by it (`nets`), a bank along a river
/// (`walls`), or the well of a village (`wells`)?
pub fn of_places(all: &Catalogue, build: BuildId) -> bool {
    all.goods.iter().any(|(_, g)| g.laid_as == Some(build)) || [crate::walls::bank(all), crate::wells::shaft(all)].contains(&Some(build))
}

impl Named {
    pub fn of(all: &Catalogue) -> Named {
        Named {
            station: all.build("station"),
            goods_yard: all.build("goods_yard"),
            quay: all.build("quay_metre"),
            wharf: all.build("wharf_metre"),
            dock: all.build("dock"),
            container_port: all.build("container_port"),
            cliff_crane: all.build("cliff_crane"),
            airfield: all.build("airfield"),
            reservoir: all.build("reservoir_dam"),
            borehole: all.build("borehole_metre"),
            farmyard: all.build("farmyard"),
            landing: all.build("fish_landing"),
        }
    }

    fn all(&self) -> [Option<BuildId>; 10] {
        [self.station, self.goods_yard, self.quay, self.wharf, self.dock, self.container_port, self.cliff_crane, self.airfield, self.reservoir, self.borehole]
    }

    /// Anything where loads go over a quay.
    pub fn is_harbour(&self, build: BuildId) -> bool {
        [self.quay, self.wharf, self.dock, self.container_port, self.cliff_crane].contains(&Some(build))
    }
    pub fn is_station(&self, build: BuildId) -> bool { [self.station, self.goods_yard, self.airfield].contains(&Some(build)) }
}
