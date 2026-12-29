use bevy::{camera::ScalingMode, gizmos::grid};
use bevy::prelude::*;

mod economy;
mod item;
mod mode;
mod player_inventory;
mod tile;
mod ui;
mod power;
mod research_system;

use item::ItemType;
use player_inventory::{PlayerInventory, SelectedItem};
use crate::research_system::{Researched, SelectedResearch};

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    fit_canvas_to_parent: true,
                    prevent_default_event_handling: true,
                    ..default()
                }),
                ..default()
            }),
            mode::ModePlugin,
            tile::TilePlugin,
            ui::UiPlugin,
            power::PowerPlugin,
        ))
        .insert_resource(economy::Money(500))
        .insert_resource(economy::ResearchPoints(0))
        .insert_resource(research_system::SelectedResearch(None))
        .init_resource::<PlayerInventory>()
        .init_resource::<SelectedItem>()
        .init_resource::<Researched>()
        .add_systems(Startup, setup_camera)
        .add_systems(Startup, test_setup)
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::from(OrthographicProjection {
            // Window size
            scaling_mode: ScalingMode::AutoMin {
                min_width: 1280.0,
                min_height: 720.0,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

fn test_setup(mut commands: Commands) {
    ui::spawn_popup(commands, "Welcome!".parse().unwrap());
}
 
