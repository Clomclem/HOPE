use std::collections::{HashMap, VecDeque};

use bevy::ecs::{
    component::Component,
    entity::Entity,
    system::{Commands, Query},
};

use crate::map::Map;
use crate::pops::Members;
use crate::province::{Province, ProvinceId};

#[derive(Component, Hash, Debug)]
#[require(Controls)]
pub struct Country {
    tag: String,
    name: String,
    /// Map/UI colour, stored as RGBA bytes so `Country` stays `Hash`.
    color: [u8; 4],
}

impl Country {
    pub fn tag(&self) -> &str {
        self.tag.as_str()
    }
    pub fn name(&self) -> &str {
        self.name.as_str()
    }
    /// The country's colour as linear-ish RGBA floats for the shader palette.
    pub fn color(&self) -> [f32; 4] {
        [
            self.color[0] as f32 / 255.0,
            self.color[1] as f32 / 255.0,
            self.color[2] as f32 / 255.0,
            self.color[3] as f32 / 255.0,
        ]
    }

    pub fn new(tag: String, name: String, color: [u8; 4]) -> Country {
        Country { tag, name, color }
    }
}

/// Put on a province entity; points to the [`Country`] that controls it.
#[derive(Component, Debug)]
#[relationship(relationship_target = Controls)]
pub struct ControlledBy(pub Entity);

/// Auto-maintained on a [`Country`]: the provinces it controls.
#[derive(Component, Default)]
#[relationship_target(relationship = ControlledBy)]
pub struct Controls(Vec<Entity>);
