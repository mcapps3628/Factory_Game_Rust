use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::economy::Money;
use crate::mode::PlayerMode;
use crate::tile::{TILE_SIZE, cursor_grid_pos, grid_to_world, PlaceDirection};

#[derive(Component)]
pub struct MoneyText;

#[derive(Component)]
pub struct ModeText;

#[derive(Component)]
pub struct RotationPreview;

pub fn spawn_hud(mut commands: Commands) {
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|hud| {
            hud.spawn((
                MoneyText,
                Text::new(""),
                TextColor(Color::WHITE),
                TextFont {
                    font_size: FontSize::Px(20.0),
                    ..default()
                },
            ));
            hud.spawn((
                ModeText,
                Text::new(""),
                TextColor(Color::srgb(0.8, 0.8, 0.8)),
                TextFont {
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
            ));
        });
}

pub fn update_hud(
    money: Res<Money>,
    state: Res<State<PlayerMode>>,
    mut money_text: Single<&mut Text, (With<MoneyText>, Without<ModeText>)>,
    mut mode_text: Single<&mut Text, With<ModeText>>,
) {
    if money.is_changed() {
        money_text.0 = format!("${}", money.0);
    }
    if state.is_changed() {
        mode_text.0 = format!(
            "Mode: {:?}   [B] Build   [P] Power   [Esc] Cancel",
            state.get()
        );
    }
}

pub fn spawn_rotation_preview(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    commands.spawn((
        RotationPreview,
        Sprite {
            image: asset_server.load("tiles/conveyor.png"), //TODO: New image
            color: Color::srgba(1.0, 1.0, 1.0, 0.35),
            custom_size: Some(Vec2::new(TILE_SIZE, TILE_SIZE)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 10.0),
    ));
}

pub fn despawn_rotation_preview(
    mut commands: Commands,
    preview_q: Query<Entity, With<RotationPreview>>,
) {
    for entity in &preview_q {
        commands.entity(entity).despawn();
    }
}

pub fn update_rotation_preview(
    window: Single<&Window, With<PrimaryWindow>>,
    camera_q: Single<(&Camera, &GlobalTransform)>,
    mut commands: Commands,
    mut preview_transform: Single<&mut Transform, With<RotationPreview>>,
    place_direction: Res<PlaceDirection>,
) {
    let (camera, cam_t) = *camera_q;

    if let Some(grid_pos) = cursor_grid_pos(&window, camera, cam_t) {
        if let Some(grid_pos) = cursor_grid_pos(&window, camera, cam_t) {
            let world_pos = grid_to_world(grid_pos);
            preview_transform.translation.x = world_pos.x;
            preview_transform.translation.y = world_pos.y;
            preview_transform.rotation = place_direction.0.to_quat();
            //TODO: Add visibility
        } else {
            //TODO: Remove visibility
        }
    }
}