use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::economy::Money;
use crate::mode::PlayerMode;
use crate::tile::{TILE_SIZE, cursor_grid_pos, grid_to_world, PlaceDirection};

const POPUP_TIME: f32 = 5.0;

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
            "Mode: {:?}   [Q] Build   [W] Power   [E] Research   [Esc] View",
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

#[derive(Component)]
pub struct SlideOut {
    duration: Timer,
    distance_x: Val,
}

#[derive(Component)]
pub struct SlideIn {
    duration: Timer,
    distance_x: Val,
}

pub fn spawn_popup(
    mut commands: Commands,
    text: String
) {
    let entity = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(16.0),
                right: px(16.0),
                padding: UiRect::all(px(12.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)),
            UiTransform::from_translation(Val2::new(percent(120.0), px(0.0))),
            SlideIn {
                duration: Timer::from_seconds(0.4, TimerMode::Once),
                distance_x: percent(120.0),
            },
            children![Text::new(text)],
        ))
        .id();

    let mut delayed = commands.delayed();

    // Remove SlideIn so it doesn't overwrite SlideOut!
    delayed
        .secs(POPUP_TIME)
        .entity(entity)
        .remove::<SlideIn>()
        .insert(SlideOut {
            duration: Timer::from_seconds(0.4, TimerMode::Once),
            distance_x: percent(120.0),
        });

    // Despawn entity
    delayed.secs(POPUP_TIME + 0.4).entity(entity).despawn();
}

pub fn animate_slide_in(
    time: Res<Time>,
    mut query: Query<(&mut SlideIn, &mut UiTransform)>,
) {
    for (mut slide, mut transform) in &mut query {
        slide.duration.tick(time.delta());
        let t = slide.duration.fraction();
        let eased = 1.0 - (1.0 - t).powi(3); // Cubic ease-out

        if let Val::Percent(target_pct) = slide.distance_x {
            // Counts DOWN from 120% -> 0%
            transform.translation.x = percent(target_pct * (1.0 - eased));
        }
    }
}

pub fn animate_slide_out(
    time: Res<Time>,
    mut query: Query<(&mut SlideOut, &mut UiTransform)>,
) {
    for (mut slide, mut transform) in &mut query {
        slide.duration.tick(time.delta());
        let t = slide.duration.fraction();
        let eased = t * t * t; // Cubic ease-in

        if let Val::Percent(target_pct) = slide.distance_x {
            // Counts UP from 0% -> 120%
            transform.translation.x = percent(target_pct * eased);
        }
    }
}
