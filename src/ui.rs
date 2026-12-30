mod build_menu;
mod hud;
mod power_menu;
mod research_menu;
mod tile_config_menu;

use bevy::prelude::*;
use crate::mode;
use crate::mode::{cursor_over_ui, PlayerMode, cursor_not_over_ui};
pub use hud::spawn_popup;

use bevy::picking::hover::Hovered;
use bevy::ui_widgets::Button;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<build_menu::ActiveTab>()
            .add_systems(
                Startup,
                (build_menu::spawn_build_ui, hud::spawn_hud, research_menu::spawn_research_ui,),
            )
            .add_systems(OnEnter(PlayerMode::Build), hud::spawn_rotation_preview)
            .add_systems(OnExit(PlayerMode::Build), hud::despawn_rotation_preview)
            .add_systems(OnEnter(PlayerMode::Research), research_menu::toggle_research_ui)
            .add_systems(OnExit(PlayerMode::Research), research_menu::toggle_research_ui)
            .add_systems(
                Update,
                (
                    build_menu::cycle_tabs.run_if(in_state(PlayerMode::Build)),
                    build_menu::update_tabs,
                    build_menu::scroll_tabs
                        .run_if(in_state(PlayerMode::Build))
                        .run_if(cursor_over_ui),
                    build_menu::highlight_tiles,
                    build_menu::hide_locked_tabs,
                    hud::animate_slide_out,
                    hud::animate_slide_in,
                    research_menu::highlight_research,
                ),
            )
            .add_systems(
                Update,
                (
                    sync_panels,
                    lighten_hovered,
                    hud::update_hud,
                    hud::update_rotation_preview
                        .run_if(in_state(PlayerMode::Build)),
                    mode::update_cursor,
                ),
            )
            .init_resource::<build_menu::ActiveTab>()
            .init_resource::<tile_config_menu::ConfigTarget>() // add this
            .add_systems(
                Update,
                (
                    tile_config_menu::click_to_configure
                        .run_if(in_state(PlayerMode::View))
                        .run_if(cursor_not_over_ui),
                    tile_config_menu::close_on_escape,
                    tile_config_menu::rebuild_panel,
                    tile_config_menu::update_info,
                    tile_config_menu::highlight_recipes,
                ),
            );
        let _ = app.try_register_required_components::<Button, Hovered>();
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

fn lighten_hovered(
    mut commands: Commands,
    buttons: Query<(Entity, &Hovered), (With<Button>, Changed<Hovered>)>,
) {
    let tint = Color::srgba(1.0, 1.0, 1.0, 0.05);

    for (entity, hovered) in &buttons {
        if hovered.get() {
            commands.entity(entity).insert(BackgroundGradient::from(LinearGradient::to_bottom(
                vec![ColorStop::auto(tint), ColorStop::auto(tint)],
            )));
        } else {
            commands.entity(entity).remove::<BackgroundGradient>();
        }
    }
}