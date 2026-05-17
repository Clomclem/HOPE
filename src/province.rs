use bevy::ecs::component::Component;

use crate::pops::{Members};

pub enum RGO {
    WHEAT,
    CUM,
    POOP,
}

#[derive(Component)]
#[require(Members)]
pub struct Province {
    name: String,
    rgo: RGO,
}

impl Province {
    pub fn rgo(&self) -> &RGO {
        &self.rgo
    }
    pub fn name(&self) -> &String {
        &self.name
    }
}

// TODO: Owns provinces and is owned by a country
#[derive(Component)]
#[require(Members)]
pub struct State {
    name: String,
}