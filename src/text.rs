use bevy::{
    asset::AssetServer,
    camera::Camera,
    color::palettes::css::{BLUE, GOLD, GRAY},
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    ecs::{
        component::Component,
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

#[derive(Component)]
pub struct FpsText;

#[derive(Component)]
pub struct PositionText;

pub fn spawn_text(commands: &mut Commands, asset_server: &Res<AssetServer>) {
    commands
        .spawn((
            // Create a Text with multiple child spans.
            Text::new("FPS: "),
            TextFont {
                // This font is loaded and will be used instead of the default font.
                font: asset_server.load("fonts/Roboto-VariableFont_wdth,wght.ttf"),
                font_size: 42.0,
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
                font: asset_server.load("fonts/Roboto-VariableFont_wdth,wght.ttf"),
                font_size: 33.0,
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
                font: asset_server.load("fonts/Roboto-VariableFont_wdth,wght.ttf"),
                font_size: 42.0,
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
                font: asset_server.load("fonts/Roboto-VariableFont_wdth,wght.ttf"),
                font_size: 33.0,
                ..Default::default()
            },
            TextColor(BLUE.into()),
            PositionText,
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
