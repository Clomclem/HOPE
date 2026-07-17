use bevy::ecs::component::Component;

use crate::pops::{Members};

pub type ProvinceId = u64;

// TODO Multiple RGO's for one thing
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct RGO(pub u64);

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Terrain(pub u64);

// TODO: Add productivity, to simulate the economic activity and thus the population capacity a province can support.
#[derive(Component, Hash, Debug)]
#[require(Members)]
pub struct Province {
    id: ProvinceId,
    name: String,
    rgo: RGO,
    terrain: Terrain,
}

// Getters, because why would one need to modify a province after its already created? (actually, future feature)
impl Province {
    pub fn rgo(&self) -> RGO {
        self.rgo
    }
    pub fn name(&self) -> &str {
        self.name.as_str()
    }
    pub fn terrain(&self) -> Terrain {
        self.terrain
    }
    pub fn id(&self) -> ProvinceId {
        self.id
    }

    pub fn new(
    id: ProvinceId,
    name: String,
    rgo: RGO,
    terrain: Terrain) -> Province {
        Province { id, name, rgo, terrain }
    }
}

impl PartialEq for Province {
    fn eq(&self, other: &Province) -> bool {
        self.id == other.id
    }
}

impl Eq for Province {}

// TODO: Owns provinces and is owned by a country
#[derive(Component)]
#[require(Members)]
pub struct State {
    name: String,
}