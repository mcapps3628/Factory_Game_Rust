use bevy::prelude::*;
use crate::item::ItemType;
use crate::tile::TileType;

// List of researched tiles
#[derive(Resource)]
pub struct Researched (&'static [TileType]);

pub struct ResearchDef {
    pub name: &'static str,
    pub prerequisite: Option<ResearchType>,
    pub items: &'static [(ItemType, u32)],
    pub reward: &'static [TileType],
}

impl ResearchDef {
    // Starting point for definitions.
    const BASE: ResearchDef = ResearchDef {
        name: "",
        prerequisite: None,
        items: &[],
        reward: &[],
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResearchType {
    //TODO: Research Tech Here
}