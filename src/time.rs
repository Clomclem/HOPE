use bevy::prelude::*;

// The actual in-game calendar
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameDate {
    pub year: u16,
    pub month: u8, // 1-12
    pub day: u8,   // 1-31
}

impl Default for GameDate {
    fn default() -> Self {
        Self {
            year: 1836,
            month: 1,
            day: 1,
        }
    }
}

impl GameDate {
    pub fn advance_day(&mut self) {
        self.day += 1;
        if self.day > days_in_month(self.month, self.year) {
            self.day = 1;
            self.month += 1;
            if self.month > 12 {
                self.month = 1;
                self.year += 1;
            }
        }
    }

    pub fn to_string(&self) -> String {
        format!("{:02}.{:02}.{}", self.day, self.month, self.year)
    }

    pub fn just_entered_new_month(&self, previous: &GameDate) -> bool {
        self.month != previous.month || self.year != previous.year
    }

    pub fn just_entered_new_year(&self, previous: &GameDate) -> bool {
        self.year != previous.year
    }
}

fn days_in_month(month: u8, year: u16) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

// Controls how fast time passes in real time
#[derive(Resource, Debug)]
pub struct GameClock {
    /// Accumulated real seconds since last game day
    pub accumulated: f32,
    /// How many real seconds one game day takes at 1× speed
    pub seconds_per_game_day: f32,
    /// Current speed multiplier (1.0 = normal, 2.0 = fast, etc.)
    pub speed: f32,
    pub paused: bool,
}

impl Default for GameClock {
    fn default() -> Self {
        Self {
            accumulated: 0.0,
            // Feel free to tune: 1.5–3.0 seconds per day at 1× feels good
            seconds_per_game_day: 2.0,
            speed: 1.0,
            paused: false,
        }
    }
}

#[derive(Message, Debug, Clone, Copy)]
pub struct DayTickMessage {
    pub new_date: GameDate,
    pub previous_date: GameDate,
}

#[derive(Message, Debug, Clone, Copy)]
pub struct MonthTickMessage {
    pub new_date: GameDate,
    pub previous_date: GameDate,
}

#[derive(Message, Debug, Clone, Copy)]
pub struct YearTickMessage {
    pub new_date: GameDate,
    pub previous_date: GameDate,
}

pub fn advance_game_time(
    mut clock: ResMut<GameClock>,
    mut date: ResMut<GameDate>,
    time: Res<Time>,
    mut ev_day_tick: MessageWriter<DayTickMessage>,
    mut ev_month_tick: MessageWriter<MonthTickMessage>,
    mut ev_year_tick: MessageWriter<YearTickMessage>,
) {
    if clock.paused || clock.speed <= 0.0 {
        return;
    }

    // Accumulate real time scaled by game speed
    clock.accumulated += time.delta_secs() * clock.speed;

    // Process every full game day that has passed (handles high speeds + long frames)
    while clock.accumulated >= clock.seconds_per_game_day {
        clock.accumulated -= clock.seconds_per_game_day;

        let previous_date = *date;
        date.advance_day();

        // Fire the daily tick event
        ev_day_tick.write(DayTickMessage {
            new_date: *date,
            previous_date,
        });

        if date.just_entered_new_month(&previous_date) {
            ev_month_tick.write(MonthTickMessage {
                new_date: *date,
                previous_date,
            });

            if date.just_entered_new_year(&previous_date) {
                ev_year_tick.write(YearTickMessage {
                    new_date: *date,
                    previous_date,
                });
            }
        }
    }
}
