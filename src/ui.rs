use bevy::{color::palettes::basic::*, input_focus::InputFocus, prelude::*};

use crate::{time::GameClock};

const NORMAL_BUTTON: Color = Color::srgb(0.15, 0.15, 0.15);
const HOVERED_BUTTON: Color = Color::srgb(0.25, 0.25, 0.25);
const PRESSED_BUTTON: Color = Color::srgb(0.35, 0.75, 0.35);

#[derive(Component, Debug, PartialEq, Clone, Copy)]
pub enum TimeButtons {
    DECREASE,
    PLAY,
    INCREASE,
}

pub fn create_ui(mut commands: Commands, assets: Res<AssetServer>) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: px(60),
            right: px(5),
            width: Val::Px(50.0 + 50.0 + 120.0 + 60.0),
            height: Val::Px(70.0),
            flex_direction: FlexDirection::Row, // Main axis is horizontal
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(percent(50)),
            ..default()
        },
        BackgroundColor(Color::srgba_u8(219, 174, 48, 220)),
        children![
            (button(&assets, TimeButtons::DECREASE)),
            (button(&assets, TimeButtons::PLAY)),
            (button(&assets, TimeButtons::INCREASE))
        ],
    ));
}

fn button(asset_server: &AssetServer, button_type: TimeButtons) -> impl Bundle {
    (
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            align_self: match button_type {
                TimeButtons::DECREASE => AlignSelf::Start,
                TimeButtons::PLAY => AlignSelf::Center,
                TimeButtons::INCREASE => AlignSelf::End,
            },
            ..default()
        },
        children![(
            Button,
            Node {
                width: match button_type {
                    TimeButtons::DECREASE => px(50),
                    TimeButtons::PLAY => px(120),
                    TimeButtons::INCREASE => px(50),
                },
                height: px(50),
                border: UiRect::all(px(3)),
                // horizontally center child text
                justify_content: JustifyContent::Center,
                // vertically center child text
                align_items: AlignItems::Center,
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BorderColor::all(Color::BLACK),
            BackgroundColor(Color::srgb_u8(34, 149, 181)),
            button_type,
            children![(
                match button_type {
                    TimeButtons::DECREASE => Text::new("<"),
                    TimeButtons::PLAY => Text::new("Play"),
                    TimeButtons::INCREASE => Text::new(">"),
                },
                TextFont {
                    font: asset_server
                        .load("fonts/Roboto-VariableFont_wdth,wght.ttf")
                        .into(),
                    font_size: bevy::text::FontSize::Px(33.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                TextShadow::default(),
            )]
        )],
    )
}

pub fn update_button(
    mut input_focus: ResMut<InputFocus>,
    mut interaction_query: Query<
        (
            Entity,
            &Interaction,
            &mut BackgroundColor,
            &TimeButtons,
            &mut BorderColor,
            &mut Button,
            &Children,
        ),
        Changed<Interaction>,
    >,
    mut clock: ResMut<GameClock>,
    mut text_query: Query<&mut Text>,
) {
    for (entity, interaction, mut color, button_type, mut border_color, mut button, children) in
        &mut interaction_query
    {
        let mut text = text_query.get_mut(children[0]).unwrap();

        match *interaction {
            Interaction::Pressed => {
                input_focus.set(entity, bevy::input_focus::FocusCause::Pressed);
                match button_type {
                    TimeButtons::DECREASE => {
                        // TODO: Turn this into a speed bimap
                        clock.speed = match clock.speed {
                            0.5 => 0.25,
                            1.0 => 0.5,
                            2.0 => 1.0,
                            3.0 => 2.0,
                            4.0 => 5.0,
                            5.0 => 4.0,
                            10.0 => 5.0,
                            15.0 => 10.0,
                            20.0 => 15.0,
                            30.0 => 20.0,
                            50.0 => 30.0,
                            _ => clock.speed,
                        };
                    },
                    TimeButtons::PLAY => {
                        if **text == "Pause" {
                            **text = "Play".to_string();
                        } else {
                            **text = "Pause".to_string();
                        }
                        clock.paused = !clock.paused;
                    },
                    TimeButtons::INCREASE => {
                        clock.speed = match clock.speed {
                            0.25 => 0.5,
                            0.5 => 1.0,
                            1.0 => 2.0,
                            2.0 => 3.0,
                            3.0 => 4.0,
                            4.0 => 5.0,
                            5.0 => 10.0,
                            10.0 => 15.0,
                            15.0 => 20.0,
                            20.0 => 30.0,
                            30.0 => 50.0,
                            _ => clock.speed,
                        };
                    },
                };
                *color = PRESSED_BUTTON.into();
                *border_color = BorderColor::all(RED);

                // The accessibility system's only update the button's state when the `Button` component is marked as changed.
                button.set_changed();
            }
            Interaction::Hovered => {
                input_focus.set(entity, bevy::input_focus::FocusCause::Navigated);
                *color = HOVERED_BUTTON.into();
                *border_color = BorderColor::all(Color::WHITE);
                button.set_changed();
            }
            Interaction::None => {
                input_focus.clear();
                *color = NORMAL_BUTTON.into();
                *border_color = BorderColor::all(Color::BLACK);
            }
        }
    }
}
