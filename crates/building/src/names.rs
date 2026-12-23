//! The few things built that design page 8 names itself, because a way has to end in
//! something: found once by their keys, each possibly missing.

use base::BuildId;
use facts::Catalogue;

#[derive(Clone, Copy, Debug, Default)]
pub struct Named {
    pub station: Option<BuildId>,
    pub goods_yard: Option<BuildId>,
    pub quay: Option<BuildId>,
    pub dock: Option<BuildId>,
    pub container_port: Option<BuildId>,
    pub cliff_crane: Option<BuildId>,
    pub airfield: Option<BuildId>,
    pub reservoir: Option<BuildId>,
    pub borehole: Option<BuildId>,
    /// Barns and byres. They stand on the farms they belong to, one here and one there, on ground
    /// that is a farm's already, and never all in one yard outside the town.
    pub farmyard: Option<BuildId>,
}

impl Named {
    pub fn of(all: &Catalogue) -> Named {
        Named {
            station: all.build("station"),
            goods_yard: all.build("goods_yard"),
            quay: all.build("quay_metre"),
            dock: all.build("dock"),
            container_port: all.build("container_port"),
            cliff_crane: all.build("cliff_crane"),
            airfield: all.build("airfield"),
            reservoir: all.build("reservoir_dam"),
            borehole: all.build("borehole_metre"),
            farmyard: all.build("farmyard"),
        }
    }

    /// Anything where loads go over a quay.
    pub fn is_harbour(&self, build: BuildId) -> bool {
        [self.quay, self.dock, self.container_port, self.cliff_crane].contains(&Some(build))
    }
    pub fn is_station(&self, build: BuildId) -> bool { [self.station, self.goods_yard, self.airfield].contains(&Some(build)) }
}
