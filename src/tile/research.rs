use bevy::prelude::*;
use crate::economy::Money;
use crate::item::ItemType;
use crate::tile::port::Ports;

#[derive(Component)]
pub struct Researcher;

pub fn research_items(mut researchers: Query<&mut Ports, With<Researcher>>, mut money: ResMut<Money>) {
    for mut ports in &mut researchers {
        for port in ports.0.iter_mut() {
            if let Some(item) = port.slot.take() {
                //TODO: Add items to research list
            }
        }
    }
}