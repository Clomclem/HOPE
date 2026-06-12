use bevy::ecs::{message::MessageReader, system::Res};

use crate::time::{DayTickMessage, GameDate};

pub fn daily_tick(
    mut ev_day: MessageReader<DayTickMessage>,
    date: Res<GameDate>,
) {
    for ev in ev_day.read() {

    }
}

fn monthly_tick() {
    
}