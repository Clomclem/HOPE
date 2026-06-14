use bevy::ecs::{message::MessageReader, system::Res};

use crate::time::{DayTickMessage, GameDate, MonthTickMessage, YearTickMessage};

pub fn daily_tick(
    mut me_day: MessageReader<DayTickMessage>
) {
    for message in me_day.read() {

    }
}

pub fn monthly_tick(mut me_month: MessageReader<MonthTickMessage>) {
    
}

pub fn yearly_tick(mut me_year: MessageReader<YearTickMessage>) {
    
}