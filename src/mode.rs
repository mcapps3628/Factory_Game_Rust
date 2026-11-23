use bevy::prelude::*;
use bevy::window::{CursorIcon, PrimaryWindow, SystemCursorIcon};

#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlayerMode {
    #[default]
    Build,
    Normal,
    Inventory,
    Power,
}

pub struct ModePlugin;

impl Plugin for ModePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<PlayerMode>()
            .add_systems(Update, change_mode);
    }
}

fn change_mode(
    keys: Res<ButtonInput<KeyCode>>,
    current: Res<State<PlayerMode>>,
    mut next: ResMut<NextState<PlayerMode>>,
) {
    let mode = *current.get();
    let toggle = |target: PlayerMode| {
        if mode == target {
            PlayerMode::Normal
        } else {
            target
        }
    };

    if keys.just_pressed(KeyCode::KeyB) {
        next.set(toggle(PlayerMode::Build));
    }
    if keys.just_pressed(KeyCode::KeyE) {
        next.set(toggle(PlayerMode::Inventory));
    }
    if keys.just_pressed(KeyCode::Escape) {
        next.set(PlayerMode::Normal);
    }
    if keys.just_pressed(KeyCode::KeyP) {
        next.set(toggle(PlayerMode::Power));
    }
}

pub fn cursor_not_over_ui(interactions: Query<&Interaction>) -> bool {
    interactions.iter().all(|i| *i == Interaction::None)
}

pub fn cursor_over_ui(interactions: Query<&Interaction>) -> bool {
    interactions.iter().any(|i| *i != Interaction::None)
}

/// Cursor handling

pub fn update_cursor(
    mut commands: Commands,
    window: Single<Entity, With<PrimaryWindow>>,
    state: Res<State<PlayerMode>>,
) {
    // Only do work when something that affects the icon changed
    if !state.is_changed() {
        return;
    }

    let icon = match state.get() {
        PlayerMode::Build => SystemCursorIcon::Pointer,
        PlayerMode::Inventory => SystemCursorIcon::Pointer,
        PlayerMode::Normal => SystemCursorIcon::Default,
        PlayerMode::Power => SystemCursorIcon::Crosshair,
    };

    commands.entity(*window).insert(CursorIcon::from(icon));
}