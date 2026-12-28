mod build_menu;
mod hud;
mod power_menu;
mod research_ui;

use bevy::prelude::*;
use crate::mode;
use crate::mode::{cursor_over_ui, PlayerMode};

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<build_menu::ActiveTab>()
            .add_systems(
                Startup,
                (build_menu::spawn_build_ui, hud::spawn_hud, research_ui::spawn_research_ui,),
            )
            .add_systems(OnEnter(PlayerMode::Build), hud::spawn_rotation_preview)
            .add_systems(OnExit(PlayerMode::Build), hud::despawn_rotation_preview)
            .add_systems(OnEnter(PlayerMode::Research), research_ui::toggle_research_ui)
            .add_systems(OnExit(PlayerMode::Research), research_ui::toggle_research_ui)
            .add_systems(
                Update,
                (
                    build_menu::cycle_tabs.run_if(in_state(PlayerMode::Build)),
                    build_menu::update_tabs,
                    build_menu::scroll_tabs
                        .run_if(in_state(PlayerMode::Build))
                        .run_if(cursor_over_ui),
                    build_menu::highlight_tiles,
                ),
            )
            .add_systems(
                Update,
                (
                    sync_panels,
                    hud::update_hud,
                    hud::update_rotation_preview
                        .run_if(in_state(PlayerMode::Build)),
                    mode::update_cursor,
                ),
            );
    }
}

/// Panel root mode to switch modes on.
#[derive(Component)]
pub struct ModePanel(pub PlayerMode);

/// Use Display::None to remove interaction too.
fn sync_panels(
    state: Res<State<PlayerMode>>,
    mut panels: Query<(&ModePanel, &mut Node)>,
) {
    if !state.is_changed() {
        return;
    }
    for (panel, mut node) in &mut panels {
        node.display = if panel.0 == *state.get() {
            Display::Flex
        } else {
            Display::None
        };
    }
}

/// Darkens a color; used for "not selected" buttons.
fn dimmed(color: Color) -> Color {
    let c = color.to_srgba();
    Color::srgb(c.red * 0.45, c.green * 0.45, c.blue * 0.45)
}