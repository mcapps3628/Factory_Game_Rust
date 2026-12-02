use bevy::{camera::ScalingMode, gizmos::grid};
use bevy::prelude::*;

mod economy;
mod item;
mod mode;
mod player_inventory;
mod tile;
mod ui;
mod sell;
mod power;
mod research_system;

use crate::sell::click_to_sell;
use item::ItemType;
use player_inventory::{PlayerInventory, SelectedItem};

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    fit_canvas_to_parent: true,
                    prevent_default_event_handling: false,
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
        .init_resource::<PlayerInventory>()
        .init_resource::<SelectedItem>()
        .add_systems(Startup, (setup_camera, give_starting_items))
        .add_systems(Update, click_to_sell)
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

// TEMP: so there is something to put into furnaces while testing
fn give_starting_items(mut player: ResMut<PlayerInventory>) {
    player.add(ItemType::IronOre, 20);
}
 
