use bevy::prelude::*;
use super::def::PowerNode;
use crate::tile::{Tile, TileType};

// Positive = produces, negative = consumes
fn power_of(tile_type: TileType) -> Option<f32> {
    match tile_type {
        TileType::Furnace => Some(-20.0),
        TileType::WireMaker => Some(-20.0),
        TileType::Press => Some(-20.0),
        TileType::CoalMine => Some(-10.0),
        TileType::IronMine => Some(-10.0),

        //Power tiles
        TileType::PowerPole => Some(0.0),
        TileType::SolarPanel => Some(50.0),
        _ => None,
    }
}

pub fn attach_power(mut commands: Commands, new_tiles: Query<(Entity, &Tile), Added<Tile>>) {
    for (entity, tile) in &new_tiles {
        if let Some(power) = power_of(tile.tile_type) {
            commands.entity(entity).insert(PowerNode { power, ..default() });
        }
    }
}