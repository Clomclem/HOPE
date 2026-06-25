use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::input::mouse::{MouseButton, MouseMotion, MouseWheel};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

/// Resource that holds the logical camera state (focus point on the map + velocity).
#[derive(Resource)]
pub struct StrategyCameraController {
    pub focus: Vec2,
    pub height: f32,
    pub velocity: Vec2,
    pub yaw: f32,
}

impl Default for StrategyCameraController {
    fn default() -> Self {
        Self {
            focus: Vec2::new(0.0, 0.0), // center of the map
            height: 25.0,
            velocity: Vec2::ZERO,
            yaw: PI,
        }
    }
}

const MAX_HEIGHT: f32 = 40.0;
const MIN_HEIGHT: f32 = 5.0;
const MAP_SIZE: Vec2 = Vec2::new(120.0, 60.0);

// Tuning constants (tweak to taste)
const ACCELERATION: f32 = 3000.0;
const DAMPING: f32 = 6.0;
const EDGE_MARGIN: f32 = 15.0; // pixels from screen edge
const EDGE_SPEED_MULTIPLIER: f32 = 0.05;
const MOUSE_DRAG_SENSITIVITY: f32 = 0.85; // world units per pixel at height=10
const MAX_CAMERA_SPEED: f32 = 20.0;
const ZOOM_SPEED: f32 = 4.5;

pub fn input_handler(
    mut camera_query: Query<&mut Transform, With<Camera3d>>,
    input: Res<ButtonInput<KeyCode>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut mouse_motion: MessageReader<MouseMotion>,
    mut mouse_wheel: MessageReader<MouseWheel>,
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut controller: ResMut<StrategyCameraController>,
) {
    let dt = time.delta_secs().min(0.1);
    let Ok(window) = windows.single() else {
        return;
    };

    // =====================
    // 1. Build movement direction (keyboard + edge scrolling)
    // =====================
    let mut pan_dir = Vec2::ZERO;

    // Keyboard
    if input.pressed(KeyCode::KeyW) || input.pressed(KeyCode::ArrowUp) {
        pan_dir.y += 1.0;
    }
    if input.pressed(KeyCode::KeyS) || input.pressed(KeyCode::ArrowDown) {
        pan_dir.y -= 1.0;
    }
    if input.pressed(KeyCode::KeyA) || input.pressed(KeyCode::ArrowLeft) {
        pan_dir.x -= 1.0;
    }
    if input.pressed(KeyCode::KeyD) || input.pressed(KeyCode::ArrowRight) {
        pan_dir.x += 1.0;
    }

    // Edge scrolling
    if let Some(cursor) = window.cursor_position() {
        let size = Vec2::new(window.width(), window.height());

        if cursor.x < EDGE_MARGIN {
            let t = 1.0 - (cursor.x / EDGE_MARGIN);
            pan_dir.x -= t * EDGE_SPEED_MULTIPLIER;
        }
        if cursor.x > size.x - EDGE_MARGIN {
            let t = 1.0 - ((size.x - cursor.x) / EDGE_MARGIN);
            pan_dir.x += t * EDGE_SPEED_MULTIPLIER;
        }
        if cursor.y < EDGE_MARGIN {
            let t = 1.0 - (cursor.y / EDGE_MARGIN);
            pan_dir.y += t * EDGE_SPEED_MULTIPLIER;
        }
        if cursor.y > size.y - EDGE_MARGIN {
            let t = 1.0 - ((size.y - cursor.y) / EDGE_MARGIN);
            pan_dir.y -= t * EDGE_SPEED_MULTIPLIER;
        }
    }

    pan_dir.x = -pan_dir.x;

    // =====================
    // 2. Rotate camera 90° with Q / E (new feature)
    // =====================
    let mut did_rotate = false;
    if input.just_pressed(KeyCode::KeyQ) {
        controller.yaw += FRAC_PI_2;
        did_rotate = true;
    }
    if input.just_pressed(KeyCode::KeyE) {
        controller.yaw -= FRAC_PI_2;
        did_rotate = true;
    }
    if did_rotate {
        controller.yaw = controller.yaw.rem_euclid(TAU);
        controller.velocity = Vec2::ZERO;
    }

    // =====================
    // 3. Middle-mouse drag panning
    // =====================
    let is_dragging = mouse_buttons.pressed(MouseButton::Middle);
    let mut drag_delta = Vec2::ZERO;

    for event in mouse_motion.read() {
        if is_dragging {
            drag_delta += event.delta;
        }
    }

    if is_dragging && drag_delta.length_squared() > 0.01 {
        let scale = controller.height * MOUSE_DRAG_SENSITIVITY * 0.012;
        let world_delta = Vec2::new(-drag_delta.x * scale, drag_delta.y * scale);
        controller.focus += world_delta;
        controller.velocity = Vec2::ZERO;
    }

    // =====================
    // 4. Velocity-based panning (keyboard + edge) — now view-relative
    // =====================
    if !is_dragging {
        if pan_dir.length_squared() > 0.001 {
            // Rotate input direction according to current camera yaw
            let yaw_quat = Quat::from_rotation_y(controller.yaw);
            let world_dir = yaw_quat * Vec3::new(pan_dir.x, 0.0, pan_dir.y);
            let rotated_pan = Vec2::new(world_dir.x, world_dir.z);

            let input_dir = if rotated_pan.length() > 1.0 {
                rotated_pan.normalize()
            } else {
                rotated_pan
            };

            controller.velocity += input_dir * ACCELERATION * dt;

            // =====================
            // HARD MAXIMUM CAMERA SPEED (new)
            // =====================
            let current_max_speed = MAX_CAMERA_SPEED * (controller.height / 15.0).max(1.0); // Optional: faster when zoomed out

            if controller.velocity.length() > current_max_speed {
                controller.velocity = controller.velocity.normalize() * current_max_speed;
            }
        } else {
            controller.velocity *= (1.0 - DAMPING * dt).max(0.0);
        }

        controller.focus = controller.focus + (controller.velocity * dt);
    }

    // =====================
    // 5. Clamp to map bounds
    // =====================
    controller.focus.x = controller
        .focus
        .x
        .clamp(-(MAP_SIZE.x / 2.0), MAP_SIZE.x / 2.0);
    controller.focus.y = controller
        .focus
        .y
        .clamp(-(MAP_SIZE.y / 2.0), MAP_SIZE.y / 2.0);

    // =====================
    // 6. Mouse wheel zoom
    // =====================
    let mut zoom_delta: f32 = 0.0;
    for event in mouse_wheel.read() {
        zoom_delta += event.y;
    }
    if zoom_delta != 0.0 {
        let zoom_amount = zoom_delta * ZOOM_SPEED * (controller.height * 0.08 + 1.0);
        controller.height -= zoom_amount;
        controller.height = controller.height.clamp(MIN_HEIGHT, MAX_HEIGHT);
    }

    // =====================
    // 7. Apply to camera transform (with yaw support)
    // =====================
    if let Ok(mut transform) = camera_query.single_mut() {
        let focus_3d = Vec3::new(controller.focus.x, 0.0, controller.focus.y);

        let tilt = 0.5;
        let base_offset = Vec3::new(0.0, controller.height, -controller.height * tilt);

        // Rotate offset by yaw so camera orbits around focus
        let yaw_quat = Quat::from_rotation_y(controller.yaw);
        let camera_offset = yaw_quat * base_offset;

        transform.translation = focus_3d + camera_offset;

        // Use a horizontal "up" reference so look_at stays well-defined even when
        // the camera looks straight down (tilt == 0). A vertical up vector would be
        // parallel to the view direction and produce a degenerate rotation.
        let up = yaw_quat * Vec3::Z;
        transform.look_at(focus_3d, up);
    }
}
