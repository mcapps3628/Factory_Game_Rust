use bevy::prelude::*;
use crate::item::ItemType;
use crate::tile::TileType;

// List of researched tiles
#[derive(Resource, Default)]
pub struct Researched(pub Vec<TileType>);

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
    BasicProcessing, // Example placeholder
}

impl ResearchType {
    pub const fn def(self) -> ResearchDef {
        match self {
            Self::BasicProcessing => ResearchDef {
                name: "Basic Processing",
                prerequisite: None,
                items: &[(ItemType::IronOre, 25), (ItemType::Coal, 25)],
                reward: &[TileType::Furnace],
                ..ResearchDef::BASE
            },
        }
    }
}