use bevy::ecs::{component::Component, entity::Entity};

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Gender {
    MALE,
    FEMALE
}

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum AgeCohort {
    CHILDREN,
    ADULT,
    OLD,
}

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Culture(pub u64);

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Religion(pub u64);

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Class(pub u64);

// Add literacy and high education.
#[derive(PartialEq, Debug, Component)]
pub struct Pop {
    amount: u64,
    gender: Gender,
    culture: Culture,
    religion: Religion,
    class: Class,
    age: AgeCohort,
    fertility: f64,
}

impl Pop {
    pub fn gender(&self) -> Gender {
        self.gender
    }
    pub fn culture(&self) -> Culture {
        self.culture
    }
    pub fn religion(&self) -> Religion {
        self.religion
    }
    pub fn class(&self) -> Class {
        self.class
    }
    pub fn age(&self) -> AgeCohort {
        self.age
    }
    pub fn fertility(&self) -> f64 {
        self.fertility
    }
    pub fn amount(&self) -> u64 {
        self.amount
    }
    pub fn change_amount(&mut self, change: i64) {
        let mut new_amount = (self.amount as i64) + change;
        new_amount = new_amount.clamp(0, i64::MAX);
        self.amount = new_amount as u64;
    }

    pub fn new(amount: u64,
    gender: Gender,
    culture: Culture,
    religion: Religion,
    class: Class,
    age: AgeCohort,
    fertility: f64) -> Pop {
        Pop { amount, gender, culture, religion, class, age, fertility }
}
}

// Marker for an entity that groups the related pops (same culture/religion/class,
// differing gender/age) via the Members/MemberOf relationship.
#[derive(Component)]
pub struct Family;

#[derive(Component)]
#[relationship(relationship_target = Members)]
pub struct MemberOf(pub Entity);            // Put this on Pop entities

#[derive(Component, Default)]
#[relationship_target(relationship = MemberOf)]
pub struct Members(Vec<Entity>);