use bevy::prelude::*;

#[derive(Resource)]
pub struct Money(pub u32);

#[derive(Resource)]
pub struct ResearchPoints(pub u32);