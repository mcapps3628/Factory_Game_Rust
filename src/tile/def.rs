use bevy::prelude::*;

use crate::item::ItemType;
use crate::tile::direction::Direction;
use crate::tile::port::{PortDef, PortKind};

/// A crafting recipe. Data is shared among every tile
#[derive(Debug, Clone, Copy)]
pub struct Recipe {
    pub inputs: &'static [(ItemType, u32)],
    pub outputs: &'static [(ItemType, u32)],
    pub craft_time: f32, // seconds
}

/// Item Producing Tile
#[derive(Debug, Clone, Copy)]
pub struct ProducerDef {
    pub item: ItemType,
    pub interval: f32, // seconds per item
}

/// Direction definition for ports
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PortDirection {
    North,
    East,
    South,
    West,
}

/// Everything that is true of a tile type (not of one placed instance)
/// Get behaviors by setting to Some()
pub struct TileDef {
    pub name: &'static str,
    pub cost: u32,
    pub texture_path: &'static str,
    pub size: IVec2,
    pub ports: Vec<PortDef>,
    pub processor: &'static [Recipe],
    pub producer: Option<ProducerDef>,
    pub conveyor_speed: Option<f32>,
    pub splitter: bool,
    pub seller: bool,
    pub researcher: bool,
    pub power_wire_offset: Option<Vec2>,
}

impl TileDef {
    // Starting point for definitions.
    const BASE: TileDef = TileDef {
        name: "",
        cost: 0,
        texture_path: "",
        size: IVec2::new(1,1),
        ports: Vec::new(),
        processor: &[],
        producer: None,
        conveyor_speed: None,
        splitter: false,
        seller: false,
        researcher: false,
        power_wire_offset: Some(Vec2::ZERO),
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TileType {
    Basic,

    //Extractors
    IronMine,
    CoalMine,

    //Logistics
    Belt,
    Splitter,

    //Processors
    WireMaker,
    Press,
    Furnace,
    Seller,

    //Power
    PowerPole,
    SolarPanel,

    ResearchLab,
}

impl TileType {
    /// Every tile type.
    pub const ALL: [TileType; 12] = [
        TileType::Basic,
        TileType::Furnace,
        TileType::IronMine,
        TileType::CoalMine,
        TileType::Belt,
        TileType::Splitter,
        TileType::WireMaker,
        TileType::Press,
        TileType::Seller,
        TileType::PowerPole,
        TileType::SolarPanel,
        TileType::ResearchLab,
    ];

    pub fn def(self) -> TileDef {
        match self {

            TileType::Basic => TileDef {
                name: "Basic",
                cost: 10,
                texture_path: "tiles/basic.png", //TODO: Change to image.
                ..TileDef::BASE
            },

            TileType::Furnace => TileDef {
                name: "Furnace",
                cost: 50,
                texture_path: "tiles/furnace.png",
                processor: &[Recipe {
                    inputs: &[(ItemType::IronOre, 1), (ItemType::Coal, 1)],
                    outputs: &[(ItemType::IronIngot, 1)],
                    craft_time: 4.0,
                }],
                ports: vec![
                    PortDef { local: IVec2::ZERO, facing: Direction::West, kind: PortKind::Input },
                    PortDef { local: IVec2::new(0, 1), facing: Direction::West, kind: PortKind::Input },
                    PortDef { local: IVec2::new(1, 0), facing: Direction::East, kind: PortKind::Output },
                ],
                size: IVec2::new(2, 2),
                ..TileDef::BASE
            },

            TileType::IronMine => TileDef {
                name: "Iron Mine",
                cost: 40,
                texture_path: "tiles/miner.png",
                producer: Some(ProducerDef {
                    item: ItemType::IronOre,
                    interval: 4.0,
                }),
                ports: vec![
                    PortDef { local: IVec2::new(0, 0), facing: Direction::East, kind: PortKind::Output },
                ],
                size: IVec2::new(1, 1),
                ..TileDef::BASE
            },

            TileType::CoalMine => TileDef {
                name: "Coal Mine",
                cost: 20,
                texture_path: "tiles/miner.png",
                producer: Some(ProducerDef {
                    item: ItemType::Coal,
                    interval: 2.0,
                }),
                ports: vec![
                    PortDef { local: IVec2::new(0, 0), facing: Direction::East, kind: PortKind::Output },
                ],
                size: IVec2::new(1, 1),
                ..TileDef::BASE
            },

            TileType::Belt => TileDef {
                name: "Belt",
                cost: 5,
                texture_path: "tiles/conveyor.png",
                conveyor_speed: Some(1.0),
                ports: vec![
                    PortDef { local: IVec2::ZERO, facing: Direction::West,  kind: PortKind::Input },
                    PortDef { local: IVec2::ZERO, facing: Direction::North, kind: PortKind::Input },
                    PortDef { local: IVec2::ZERO, facing: Direction::South, kind: PortKind::Input },
                    PortDef { local: IVec2::ZERO, facing: Direction::East,  kind: PortKind::Output },
                ],
                ..TileDef::BASE
            },

            TileType::Splitter => TileDef {
                name: "Splitter",
                cost: 5,
                texture_path: "tiles/basic.png",
                ports: vec![
                    PortDef { local: IVec2::ZERO, facing: Direction::West, kind: PortKind::Input },
                    PortDef { local: IVec2::ZERO, facing: Direction::North, kind: PortKind::Output },
                    PortDef { local: IVec2::ZERO, facing: Direction::East, kind: PortKind::Output },
                    PortDef { local: IVec2::ZERO, facing: Direction::South, kind: PortKind::Output },
                ],
                splitter: true,
                ..TileDef::BASE
            },

            TileType::WireMaker => TileDef {
                name: "Wire Maker",
                cost: 50,
                texture_path: "tiles/basic.png",
                processor: &[
                    Recipe { // Iron
                        inputs: &[(ItemType::IronIngot, 1)],
                        outputs: &[(ItemType::IronWire, 1)],
                        craft_time: 2.0,
                    },
                    Recipe { // Copper
                        inputs: &[(ItemType::CopperIngot, 1)],
                        outputs: &[(ItemType::CopperWire, 1)],
                        craft_time: 2.0,
                }],
                ports: vec![
                    PortDef { local: IVec2::ZERO, facing: Direction::West, kind: PortKind::Input },
                    PortDef { local: IVec2::ZERO, facing: Direction::East, kind: PortKind::Output },
                ],
                size: IVec2::new(1, 2),
                ..TileDef::BASE
            },

            TileType::Press => TileDef {
                name: "Press",
                cost: 50,
                texture_path: "tiles/basic.png",
                processor: &[
                    Recipe { // Iron
                        inputs: &[(ItemType::IronIngot, 1)],
                        outputs: &[(ItemType::IronPlate, 1)],
                        craft_time: 2.0,
                    },
                    Recipe { // Copper
                        inputs: &[(ItemType::CopperIngot, 1)],
                        outputs: &[(ItemType::CopperPlate, 1)],
                        craft_time: 2.0,
                    },
                ],
                ports: vec![
                    PortDef { local: IVec2::ZERO, facing: Direction::West, kind: PortKind::Input },
                    PortDef { local: IVec2::ZERO, facing: Direction::East, kind: PortKind::Output },
                ],
                size: IVec2::new(1, 2),
                ..TileDef::BASE
            },

            TileType::Seller => TileDef {
                name: "Seller",
                cost: 30,
                texture_path: "tiles/basic.png",
                ports: vec![
                    PortDef { local: IVec2::ZERO, facing: Direction::West,  kind: PortKind::Input },
                ],
                size: IVec2::new(2, 2),
                seller: true,
                ..TileDef::BASE
            },

            TileType::PowerPole => TileDef {
                name: "Power Pole",
                cost: 10,
                texture_path: "tiles/basic.png",
                size: IVec2::new(1, 1),
                power_wire_offset: Some(Vec2::new(0.0, 1.0)),
                ..TileDef::BASE
            },

            TileType::SolarPanel => TileDef {
                name: "Solar Panel",
                cost: 50,
                texture_path: "tiles/basic.png",
                size: IVec2::new(1, 1),
                ..TileDef::BASE
            },

            TileType::ResearchLab => TileDef {
                name: "Research Lab",
                cost: 75,
                texture_path: "tiles/basic.png",
                ports: vec![
                    PortDef { local: IVec2::ZERO, facing: Direction::West, kind: PortKind::Input },
                    PortDef { local: IVec2::new(0, 1), facing: Direction::West, kind: PortKind::Input },
                ],
                size: IVec2::new(2, 2),
                researcher: true,
                ..TileDef::BASE
            }
        }
    }
}