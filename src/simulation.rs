use bevy::ecs::{entity::Entity, message::MessageReader, relationship::RelationshipTarget, system::{Commands, Query, Res}};

use crate::{pops::{AgeCohort, Family, Gender::FEMALE, Gender::MALE, Members, Pop}, time::{DayTickMessage, GameDate, MonthTickMessage, YearTickMessage}};

pub fn grow_population(
    mut me_day: MessageReader<DayTickMessage>,
    mut pops: Query<&mut Pop>,
    families: Query<(&Family, &Members)>,
) {
    for _message in me_day.read() {
        for family in families {
            let (mut men, mut women): 
            (Entity, Entity) = 
            (Entity::PLACEHOLDER, Entity::PLACEHOLDER);
            let (mut boys, mut girls): 
            (Entity, Entity) = 
            (Entity::PLACEHOLDER, Entity::PLACEHOLDER);
            let (mut grandpa, mut granny): 
            (Entity, Entity) = 
            (Entity::PLACEHOLDER, Entity::PLACEHOLDER);

            for member in family.1.iter() {
                let pop = pops.get(member).unwrap();
                match pop.age() {
                    AgeCohort::ADULT => {
                        match pop.gender() {
                            MALE => men = member,
                            FEMALE => women = member,
                        }
                    },
                    AgeCohort::CHILDREN => {
                        match pop.gender() {
                            MALE => boys = member,
                            FEMALE => girls = member,
                        }
                    },
                    AgeCohort::OLD => {
                        match pop.gender() {
                            MALE => grandpa = member,
                            FEMALE => granny = member,
                        }
                    },
                }
            }

            let [mut men, mut women, mut boys, mut girls, mut grandpa, mut granny] =
                pops.get_many_mut([men, women, boys, girls, grandpa, granny]).unwrap();

            let ratio = (men.amount() as f64 / women.amount() as f64).clamp(0.0, 1.0);
            let births =
            women.fertility() *
            women.amount() as f64 *
            ratio *
            0.75 / // Not all working class women can bear a child
            (365.0 * 49.0);
            boys.change_amount((births / 2.0).ceil() as i64);
            girls.change_amount((births / 2.0).ceil() as i64);

            // Age pops
            let new_adult_men = (boys.amount() as f64 / (18.0 * 365.0)).ceil() as i64;
            let new_adult_women = (girls.amount() as f64 / (18.0 * 365.0)).ceil() as i64;

            boys.change_amount(-new_adult_men);
            girls.change_amount(-new_adult_women);

            men.change_amount(new_adult_men);
            women.change_amount(new_adult_women);

            let new_old_men = (men.amount() as f64 / (54.0 * 365.0)).ceil() as i64;
            let new_old_women = (women.amount() as f64 / (54.0 * 365.0)).ceil() as i64;

            men.change_amount(-new_old_men);
            women.change_amount(-new_old_women);

            grandpa.change_amount(new_old_men);
            granny.change_amount(new_old_women);

            // Kill people

            // Yearly mortality
            let child_mortality = 0.025;
            let adult_mortality = 0.013;
            let old_mortality = 0.09;

            let boys_killed = (boys.amount() as f64 * child_mortality / 365.0) as i64;
            let girls_killed = (girls.amount() as f64 * child_mortality / 365.0) as i64;

            let men_killed = (men.amount() as f64 * adult_mortality / 365.0) as i64;
            let women_killed = (women.amount() as f64 * adult_mortality / 365.0) as i64;

            let grandpa_killed = (grandpa.amount() as f64 * old_mortality / 365.0) as i64;
            let granny_killed = (granny.amount() as f64 * old_mortality / 365.0) as i64;

            boys.change_amount(-boys_killed);
            girls.change_amount(-girls_killed);

            men.change_amount(-men_killed);
            women.change_amount(-women_killed);

            grandpa.change_amount(-grandpa_killed);
            granny.change_amount(-granny_killed);
        }
    }
}

pub fn monthly_tick(mut me_month: MessageReader<MonthTickMessage>) {
    
}

pub fn yearly_tick(mut me_year: MessageReader<YearTickMessage>) {
    
}