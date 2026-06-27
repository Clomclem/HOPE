use std::default;

use bevy::{
    asset::AssetServer,
    camera::Camera,
    color::palettes::css::{BLUE, GOLD, GRAY},
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    ecs::{
        component::Component,
        message::MessageReader,
        query::With,
        system::{Commands, Query, Res},
    },
    text::{Justify, TextColor, TextFont, TextLayout, TextSpan, Underline},
    transform::components::Transform,
    ui::{
        Node, PositionType, px,
        widget::{Text, TextShadow},
    },
    utils::default,
};

use crate::time::{DayTickMessage, GameDate};

#[derive(Component)]
pub struct FpsText;

#[derive(Component)]
pub struct PositionText;

#[derive(Component)]
pub struct DateText;

pub fn spawn_text(commands: &mut Commands, asset_server: &Res<AssetServer>) {
    commands
        .spawn((
            // Create a Text with multiple child spans.
            Text::new("FPS: "),
            TextFont {
                // This font is loaded and will be used instead of the default font.
                font: asset_server.load("fonts/Roboto-VariableFont_wdth,wght.ttf").into(),
                font_size: bevy::text::FontSize::Px(42.0),
                ..default()
            },
            Node {
                position_type: PositionType::Absolute,
                top: px(3),
                left: px(5),
                ..default()
            },
        ))
        .with_child((
            TextSpan::default(),
            TextFont {
                font: asset_server.load("fonts/Roboto-VariableFont_wdth,wght.ttf").into(),
                font_size: bevy::text::FontSize::Px(33.0),
                ..Default::default()
            },
            TextColor(BLUE.into()),
            FpsText,
        ));

    commands
        .spawn((
            // Create a Text with multiple child spans.
            Text::new("Position: "),
            TextFont {
                // This font is loaded and will be used instead of the default font.
                font: asset_server.load("fonts/Roboto-VariableFont_wdth,wght.ttf").into(),
                font_size: bevy::text::FontSize::Px(42.0),
                ..default()
            },
            Node {
                position_type: PositionType::Absolute,
                top: px(40),
                left: px(5),
                ..default()
            },
        ))
        .with_child((
            TextSpan::default(),
            TextFont {
                font: asset_server.load("fonts/Roboto-VariableFont_wdth,wght.ttf").into(),
                font_size: bevy::text::FontSize::Px(33.0),
                ..Default::default()
            },
            TextColor(BLUE.into()),
            PositionText,
        ));

    commands
        .spawn((
            // Create a Text with multiple child spans.
            Text::new("Date: "),
            TextFont {
                // This font is loaded and will be used instead of the default font.
                font: asset_server.load("fonts/Roboto-VariableFont_wdth,wght.ttf").into(),
                font_size: bevy::text::FontSize::Px(42.0),
                ..default()
            },
            Node {
                position_type: PositionType::Absolute,
                top: px(2),
                right: px(3),
                ..default()
            },
        ))
        .with_child((
            TextSpan::new(format!("1st of January of 1836")), // TODO: This hardcodes the date, make better alternative
            TextFont {
                font: asset_server.load("fonts/Roboto-VariableFont_wdth,wght.ttf").into(),
                font_size: bevy::text::FontSize::Px(24.0),
                ..Default::default()
            },
            TextColor(BLUE.into()),
            DateText,
        ));
}

pub fn fps_update(
    diagnostics: Res<DiagnosticsStore>,
    mut fps_query: Query<&mut TextSpan, With<FpsText>>,
) {
    for mut span in &mut fps_query {
        if let Some(fps) = diagnostics.get(&FrameTimeDiagnosticsPlugin::FPS)
            && let Some(value) = fps.average()
        {
            // Update the value of the second section
            **span = format!("{value:.2}");
        }
    }
}

pub fn date_update(
    mut date_query: Query<&mut TextSpan, With<DateText>>,
    mut me_day: MessageReader<DayTickMessage>,
) {
    for message in me_day.read() {
        for mut span in &mut date_query {
            let day = message.new_date.day;
            let month = message.new_date.month;
            let year = message.new_date.year;

            let day_suffix = match day {
                1 => "st",
                2 => "nd",
                3 => "rd",
                _ => "th",
            };

            let month = match month {
                1 => "January",
                2 => "February",
                3 => "March",
                4 => "April",
                5 => "May",
                6 => "June",
                7 => "July",
                8 => "August",
                9 => "September",
                10 => "October",
                11 => "November",
                12 => "December",
                _ => "Invalid month",
            };

            **span = format!("{day}{day_suffix} of {month} of {year}");
        }
    }
}

pub fn position_update(
    mut position_query: Query<&mut TextSpan, With<PositionText>>,
    mut camera_query: Query<(&mut Transform, &Camera)>,
) {
    for mut span in &mut position_query {
        for (transform, camera) in camera_query.iter_mut() {
            let pos = transform.translation;
            let (x, y, z) = (pos.x, pos.y, pos.z);
            **span = format!("{x:.2}, {y:.2}, {z:.2}");
        }
    }
}
