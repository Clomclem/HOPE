use bevy::{ecs::resource::Resource};
use bimap::{BiHashMap, BiMap};
use serde_json::Value;

use crate::{pops::{Class, Culture, Religion}, province::{RGO, Terrain}};


#[derive(Resource, Default)]
pub struct Registry {
    rgo_registry: BiMap<RGO, String>,
    terrain_registry: BiMap<Terrain, String>,
    culture_registry: BiMap<Culture, String>,
    religion_registry: BiMap<Religion, String>,
    class_registry: BiMap<Class, String>,
}

pub fn create_registry() -> Registry {
    Registry { 
        rgo_registry: BiHashMap::new(),
        terrain_registry: BiHashMap::new(),
        culture_registry: BiHashMap::new(),
        religion_registry: BiHashMap::new(),
        class_registry: BiHashMap::new(),
    }
}

pub fn optional(name : Option<&Value>) -> String {
        if let Some(str) = name && !str.is_null() {
            return str.as_str().expect("RGO is not string").to_owned();
        } else {
            return "null".to_owned();
        }
    }

impl Registry {
    pub fn rgo(&mut self, name : String) -> RGO {
        if let Some(rgo) = self.rgo_registry.get_by_right(&name) {
            return rgo.clone();
        } else {
            let rgo = RGO(self.rgo_registry.len() as u64);
            self.rgo_registry.insert(rgo, name);
            return rgo;
        }
    }

    pub fn terrain(&mut self, name : String) -> Terrain {
        if let Some(terrain) = self.terrain_registry.get_by_right(&name) {
            return terrain.clone();
        } else {
            let terrain = Terrain(self.terrain_registry.len() as u64);
            self.terrain_registry.insert(terrain, name);
            return terrain;
        }
    }

    pub fn culture(&mut self, name : String) -> Culture {
        if let Some(culture) = self.culture_registry.get_by_right(&name) {
            return culture.clone();
        } else {
            let culture = Culture(self.culture_registry.len() as u64);
            self.culture_registry.insert(culture, name);
            return culture;
        }
    }

    pub fn religion(&mut self, name : String) -> Religion {
        if let Some(religion) = self.religion_registry.get_by_right(&name) {
            return religion.clone();
        } else {
            let religion = Religion(self.religion_registry.len() as u64);
            self.religion_registry.insert(religion, name);
            return religion;
        }
    }

    pub fn class(&mut self, name : String) -> Class {
        if let Some(class) = self.class_registry.get_by_right(&name) {
            return class.clone();
        } else {
            let class = Class(self.class_registry.len() as u64);
            self.class_registry.insert(class, name);
            return class;
        }
    }
}