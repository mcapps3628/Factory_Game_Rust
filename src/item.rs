use bevy::prelude::*;

pub struct ItemDef {
    pub name: &'static str,
    pub cost: u32,
    pub color: Color, //TODO: Change to image
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum ItemType {
    Coal,
    IronOre,
    CopperOre,

    IronIngot,
    IronWire,
    IronPlate,

    CopperIngot,
    CopperWire,
    CopperPlate,
}
impl ItemType {
    pub const ALL: [ItemType; 9] = [
        ItemType::IronOre,
        ItemType::IronIngot,
        ItemType::IronPlate,
        ItemType::IronWire,
        ItemType::Coal,
        ItemType::CopperOre,
        ItemType::CopperIngot,
        ItemType::CopperPlate,
        ItemType::CopperWire,
    ];

    pub fn def(self) -> ItemDef {
        match self {

            ItemType::IronOre => ItemDef {
                name: "Iron Ore",
                cost: 1,
                color: Color::srgb(0.4, 0.7, 1.0),
            },

            ItemType::CopperOre => ItemDef {
                name: "Copper Ore",
                cost: 1,
                color: Color::srgb(0.4, 1.0, 1.0),
            },

            ItemType::IronIngot => ItemDef {
                name: "Iron Ingot",
                cost: 2,
                color: Color::srgb(1.0, 0.5, 0.2),
            },

            ItemType::CopperIngot => ItemDef {
                name: "Copper Ingot",
                cost: 2,
                color: Color::srgb(1.0, 0.5, 0.2),
            },

            ItemType::CopperPlate => ItemDef {
                name: "Copper Plate",
                cost: 10,
                color: Color::srgb(1.0, 0.1, 0.2),
            },

            ItemType::CopperWire => ItemDef {
                name: "Copper Wire",
                cost: 12,
                color: Color::srgb(0.6, 1.0, 1.0),
            },

            ItemType::IronPlate => ItemDef {
                name: "Iron Plate",
                cost: 8,
                color: Color::srgb(0.6, 1.0, 1.0),
            },

            ItemType::IronWire => ItemDef {
                name: "Iron Wire",
                cost: 10,
                color: Color::srgb(0.6, 1.0, 1.0),
            },

            ItemType::Coal => ItemDef {
                name: "Coal",
                cost: 1,
                color: Color::srgb(0.0, 0.0, 0.0),
            },


        }
    }
}