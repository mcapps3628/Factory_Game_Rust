use std::collections::HashMap;

use bevy::prelude::*;
use crate::item::ItemType;
use crate::research_system::{Researched, ResearchType, SelectedResearch};
use crate::tile::port::Ports;
use crate::ui;

// Items delivered so far, kept separately for each research.
#[derive(Resource, Default)]
pub struct ResearchProgress(pub HashMap<ResearchType, HashMap<ItemType, u32>>);

#[derive(Component)]
pub struct Researcher;

pub fn research_items(
    mut researchers: Query<&mut Ports, With<Researcher>>,
    mut selected: ResMut<SelectedResearch>,
    mut progress: ResMut<ResearchProgress>,
    mut researched: ResMut<Researched>,
    mut commands: Commands,
) {
    let Some(research) = selected.0 else { return };
    let def = research.def();

    // Already unlocked, so don't eat any items
    if def.reward.iter().all(|t| researched.0.contains(t)) {
        selected.0 = None;
        return;
    }

    let delivered = progress.0.entry(research).or_default();

    for mut ports in &mut researchers {
        for port in ports.0.iter_mut() {
            let Some(item) = port.slot else { continue };
            let have = delivered.get(&item).copied().unwrap_or(0);

            // Only take items this research still needs
            if def.items.iter().any(|&(i, n)| i == item && have < n) {
                delivered.insert(item, have + 1);
                port.slot = None;
                info!("{}: {item:?} {}", def.name, have + 1);
            }

            //TODO: Add research point sink for unaccepted items
        }
    }

    let complete = def
        .items
        .iter()
        .all(|(item, n)| delivered.get(item).copied().unwrap_or(0) >= *n);

    if complete {
        researched.0.extend_from_slice(def.reward);
        selected.0 = None;

        let text = format!("Research complete: {}", def.name);
        info!("Research complete: {}", def.name);
        ui::spawn_popup(commands, text)
    }
}