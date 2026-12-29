use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use super::{dimmed, ModePanel};
use crate::mode::PlayerMode;
use crate::research_system::Researched;
use crate::tile::{SelectedTile, TileType};

// THE PLACE YOU EDIT: which tiles appear in which tab.
// The UI below is generated from this table.

pub struct TabDef {
    pub name: &'static str,
    pub tiles: &'static [TileType],
}

pub const BUILD_TABS: &[TabDef] = &[
    TabDef {
        name: "Special",
        tiles: &[TileType::Basic, TileType::Seller, TileType::ResearchLab],
    },
    TabDef {
        name: "Machines",
        tiles: &[TileType::Furnace, TileType::WireMaker, TileType::Press],
    },
    TabDef {
        name: "Extractors",
        tiles: &[TileType::CoalMine, TileType::IronMine],
    },
    TabDef {
        name: "Power",
        tiles: &[TileType::PowerPole, TileType::SolarPanel],
    },
    TabDef {
        name: "Logistics",
        tiles: &[TileType::Belt, TileType::Splitter],
    }
];

// Layout numbers. The scroll maths below uses these, so keep them in one place.
const BUTTON_W: f32 = 100.0;
const BUTTON_H: f32 = 64.0;
const GAP: f32 = 8.0;
const VIEWPORT_W: f32 = 440.0; // how much of a tab you see at once (about 4 buttons)
const SCROLL_STEP: f32 = 40.0; // pixels per mouse-wheel notch

const TAB_ACTIVE: Color = Color::srgb(0.30, 0.30, 0.38);
const TAB_INACTIVE: Color = Color::srgb(0.15, 0.15, 0.18);

// State and markers

// Index into BUILD_TABS.
#[derive(Resource, Default)]
pub struct ActiveTab(pub usize);

// On a tab header button.
#[derive(Component)]
pub struct TabButton(pub usize);

// On a tab's clipped viewport. Shown only while its tab is active.
#[derive(Component)]
pub struct TabPanel(pub usize);

// On the wide row inside a viewport. `offset` is how far it is scrolled, in pixels.
#[derive(Component)]
pub struct ScrollRow {
    pub tab: usize,
    pub offset: f32,
    pub max_offset: f32,
}

// On each tile button.
#[derive(Component)]
pub struct TileButton(pub TileType);

// Total width of `n` buttons laid out in a row with gaps.
fn content_width(n: usize) -> f32 {
    n as f32 * BUTTON_W + n.saturating_sub(1) as f32 * GAP
}

// Spawning (generated from BUILD_TABS)

pub fn spawn_build_ui(mut commands: Commands) {
    commands
        .spawn((
            ModePanel(PlayerMode::Build), // only visible in Build mode
            Interaction::default(),       // empty panel area counts as "over UI"
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)),
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(10.0),
                left: Val::Px(10.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                padding: UiRect::all(Val::Px(8.0)),
                ..default()
            },
        ))
        .with_children(|root| {
            // Tab headers, one per entry in BUILD_TABS
            root.spawn(Node {
                column_gap: Val::Px(6.0),
                ..default()
            })
                .with_children(|row| {
                    for (index, tab) in BUILD_TABS.iter().enumerate() {
                        row.spawn((
                            Button,
                            Interaction::default(),
                            TabButton(index),
                            Node {
                                padding: UiRect::axes(Val::Px(14.0), Val::Px(6.0)),
                                ..default()
                            },
                            BackgroundColor(TAB_INACTIVE),
                        ))
                            .observe(move |_: On<Activate>, mut active: ResMut<ActiveTab>| {
                                active.0 = index;
                            })
                            .with_children(|header| {
                                header.spawn((
                                    Text::new(tab.name),
                                    TextColor(Color::WHITE),
                                    TextFont {
                                        font_size: FontSize::Px(16.0),
                                        ..default()
                                    },
                                ));
                            });
                    }
                });

            // One clipped viewport per tab, each holding a wide row of tile buttons
            for (index, tab) in BUILD_TABS.iter().enumerate() {
                let width = content_width(tab.tiles.len());

                root.spawn((
                    TabPanel(index),
                    Node {
                        width: Val::Px(VIEWPORT_W),
                        overflow: Overflow::clip(), // hides whatever sticks out of the viewport
                        ..default()
                    },
                ))
                    .with_children(|viewport| {
                        viewport
                            .spawn((
                                ScrollRow {
                                    tab: index,
                                    offset: 0.0,
                                    max_offset: (width - VIEWPORT_W).max(0.0),
                                },
                                Node {
                                    width: Val::Px(width), // as wide as ALL its buttons, wider than the viewport
                                    flex_shrink: 0.0,      // don't let flexbox squash it to fit
                                    column_gap: Val::Px(GAP),
                                    ..default()
                                },
                            ))
                            .with_children(|row| {
                                for &tile in tab.tiles {
                                    let def = tile.def();

                                    row.spawn((
                                        Button,
                                        Interaction::default(),
                                        TileButton(tile),
                                        Node {
                                            width: Val::Px(BUTTON_W),
                                            height: Val::Px(BUTTON_H),
                                            flex_shrink: 0.0,
                                            flex_direction: FlexDirection::Column,
                                            align_items: AlignItems::Center,
                                            justify_content: JustifyContent::Center,
                                            row_gap: Val::Px(2.0),
                                            ..default()
                                        },
                                        BackgroundColor(Color::BLACK),
                                    ))
                                        .observe(move |_: On<Activate>, researched: Res<Researched>, mut selected: ResMut<SelectedTile>| {
                                            if researched.is_unlocked(tile) {
                                                selected.0 = tile;
                                            }
                                        })
                                        .with_children(|button| {
                                            button.spawn((
                                                Text::new(def.name),
                                                TextColor(Color::WHITE),
                                                TextFont {
                                                    font_size: FontSize::Px(16.0),
                                                    ..default()
                                                },
                                            ));
                                            button.spawn((
                                                Text::new(format!("${}", def.cost)),
                                                TextColor(Color::srgb(0.9, 0.9, 0.9)),
                                                TextFont {
                                                    font_size: FontSize::Px(12.0),
                                                    ..default()
                                                },
                                            ));
                                        });
                                }
                            });
                    });
            }
        });
}

// Behavior

// Tab = cycle tabs, it wraps around.
pub fn cycle_tabs(keys: Res<ButtonInput<KeyCode>>, mut active: ResMut<ActiveTab>) {
    let count = BUILD_TABS.len();
    if count == 0 {
        return;
    }
    if keys.just_pressed(KeyCode::Tab) {
        active.0 = (active.0 + 1) % count;
    }
}

// Mouse wheel scrolls the ACTIVE tab's row sideways (only registered while the cursor is over UI).
pub fn scroll_tabs(
    scroll: Res<AccumulatedMouseScroll>,
    active: Res<ActiveTab>,
    mut rows: Query<(&mut ScrollRow, &mut Node)>,
) {
    if scroll.delta.y == 0.0 {
        return;
    }

    // Mice report "lines", trackpads report pixels
    let amount = match scroll.unit {
        MouseScrollUnit::Line => scroll.delta.y * SCROLL_STEP,
        MouseScrollUnit::Pixel => scroll.delta.y,
    };

    for (mut row, mut node) in &mut rows {
        if row.tab != active.0 {
            continue;
        }
        // Wheel down (negative) moves toward the later buttons. Clamp so you can't scroll past the ends.
        row.offset = (row.offset - amount).clamp(0.0, row.max_offset);
        node.left = Val::Px(-row.offset); // shift the row left inside its clipping viewport
    }
}

// Shows the active tab's viewport, hides the rest, and recolors the headers.
pub fn update_tabs(
    active: Res<ActiveTab>,
    mut panels: Query<(&TabPanel, &mut Node), Without<ScrollRow>>,
    mut headers: Query<(&TabButton, &mut BackgroundColor)>,
) {
    if !active.is_changed() {
        return;
    }
    for (panel, mut node) in &mut panels {
        node.display = if panel.0 == active.0 {
            Display::Flex
        } else {
            Display::None
        };
    }
    for (header, mut bg) in &mut headers {
        bg.0 = if header.0 == active.0 {
            TAB_ACTIVE
        } else {
            TAB_INACTIVE
        };
    }
}

// Selected tile = full color, others = darkened.
pub fn highlight_tiles(
    selected: Res<SelectedTile>,
    mut buttons: Query<(&TileButton, &mut BackgroundColor), Without<TabButton>>,
    researched: Res<Researched>,
) {
    if !selected.is_changed() {
        return;
    }
    for (button, mut bg) in &mut buttons {
        let color = Color::srgb(1.0, 0.6, 0.0);
        bg.0 = if button.0 == selected.0 {
            color
        } else {
            dimmed(color)
        };
    }
}

pub fn hide_locked_tabs(
    researched: Res<Researched>,
    mut buttons: Query<(&TileButton, &mut Node)>,
) {
    for (button, mut node) in &mut buttons {
        node.display = if researched.is_unlocked(button.0) {
            Display::Flex
        } else {
            Display::None
        };
    }
}
