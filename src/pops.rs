use bevy::ecs::{component::Component, entity::Entity};

#[derive(Clone)]
#[derive(PartialEq)]
pub enum Gender {
    MALE,
    FEMALE,
}

#[derive(Clone)]
#[derive(PartialEq)]
pub struct Culture(i64);

#[derive(Clone)]
#[derive(PartialEq)]
pub struct Religion(i64);

#[derive(Clone)]
#[derive(PartialEq)]
pub struct Class(i64);

#[derive(Clone)]
#[derive(PartialEq)]
pub enum AgeCohort {
    CHILDREN,
    YOUNG,
    MIDDLE_AGE,
    OLD,
}

#[derive(Clone, PartialEq, Component)]
pub struct Pop {
    amount: u64,
    gender: Gender,
    culture: Culture,
    religion: Religion,
    class: Class,
    age: AgeCohort,
}

pub fn new_pop(amount: u64,
    gender: Gender,
    culture: Culture,
    religion: Religion,
    class: Class,
    age: AgeCohort) -> Pop {
        Pop { amount, gender, culture, religion, class, age }
}

impl Pop {
    pub fn gender(&self) -> &Gender {
        &self.gender
    }
    pub fn culture(&self) -> &Culture {
        &self.culture
    }
    pub fn religion(&self) -> &Religion {
        &self.religion
    }
    pub fn class(&self) -> &Class {
        &self.class
    }
    pub fn age(&self) -> &AgeCohort {
        &self.age
    }
    pub fn amount(&self) -> u64 {
        self.amount
    }
    pub fn change_amount(&mut self, change: i64) {
        let mut new_amount = (self.amount as i64) + change;
        new_amount = new_amount.clamp(0, i64::MAX);
        self.amount = new_amount as u64;
    }
}

#[derive(Component)]
#[relationship(relationship_target = Members)]
pub struct MemberOf(pub Entity);            // Put this on Pop entities

#[derive(Component, Default)]
#[relationship_target(relationship = MemberOf)]
pub struct Members(Vec<Entity>);