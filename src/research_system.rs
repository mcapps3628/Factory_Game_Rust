use bevy::prelude::*;
use crate::item::ItemType;
use crate::tile::TileType;

// List of researched tiles
#[derive(Resource, Default)]
pub struct Researched(pub Vec<TileType>);

impl Researched {
    // Research is done once all its rewards are unlocked.
    pub fn is_done(&self, research: ResearchType) -> bool {
        research.def().reward.iter().all(|t| self.0.contains(t))
    }

    pub fn can_research(&self, research: ResearchType) -> bool {
        !self.is_done(research)
            && research.def().prerequisite.is_none_or(|p| self.is_done(p))
    }

    // Tiles that no research rewards are always available.
    pub fn is_unlocked(&self, tile: TileType) -> bool {
        let needs_research = ResearchType::ALL
            .iter()
            .any(|r| r.def().reward.contains(&tile));
        !needs_research || self.0.contains(&tile)
    }
}

#[derive(Resource)]
pub struct SelectedResearch(pub Option<ResearchType>);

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
    BasicProcessing,

}

impl ResearchType {
    pub const ALL: [Self; 1] = [Self::BasicProcessing]; // add new ones here
}

impl ResearchType {
    pub const fn def(self) -> ResearchDef {
        match self {
            Self::BasicProcessing => ResearchDef {
                name: "Basic Processing",
                prerequisite: None,
                items: &[(ItemType::IronOre, 25), (ItemType::Coal, 25)],
                reward: &[TileType::WireMaker, TileType::Press],
                ..ResearchDef::BASE
            },
        }
    }
}