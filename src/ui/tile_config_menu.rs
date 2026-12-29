use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};
use bevy::window::PrimaryWindow;

use crate::tile::{cursor_grid_pos, Grid, Inventory, Processor, Producer, Tile, Recipe};
use crate::ui::dimmed;

#[derive(Resource, Default)]
pub struct ConfigTarget(pub Option<Entity>);

#[derive(Component)]
pub struct ConfigPanel;

// The text inside the panel that refreshes every frame
#[derive(Component)]
pub struct ConfigInfo;

#[derive(Component)]
pub struct RecipePanel;

#[derive(Component)]
pub struct RecipeButton(pub Recipe);

pub fn click_to_configure(
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera2d>>,
    grid: Res<Grid>,
    mut target: ResMut<ConfigTarget>,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let (camera, cam_t) = *camera;
    target.0 = cursor_grid_pos(*window, camera, cam_t).and_then(|pos| grid.get(pos));
}

pub fn close_on_escape(keys: Res<ButtonInput<KeyCode>>, mut target: ResMut<ConfigTarget>) {
    if keys.just_pressed(KeyCode::Escape) {
        target.0 = None;
    }
}

pub fn close_config(mut target: ResMut<ConfigTarget>) {
    target.0 = None;
}

pub fn rebuild_panel(
    mut commands: Commands,
    target: Res<ConfigTarget>,
    panels: Query<Entity, With<ConfigPanel>>,
    tiles: Query<&Tile>,
) {
    if !target.is_changed() {
        return;
    }
    for panel in &panels {
        commands.entity(panel).despawn();
    }
    let Some(tile) = target.0.and_then(|e| tiles.get(e).ok()) else {
        return;
    };

    commands
        .spawn((
            ConfigPanel,
            Interaction::default(),
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)),
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(20.0),
                top: Val::Px(20.0),
                width: Val::Px(240.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                padding: UiRect::all(Val::Px(12.0)),
                ..default()
            },
        ))

        .with_children(|panel| {
            panel.spawn((
                Text::new(tile.tile_type.def().name),
                TextColor(Color::WHITE),
                TextFont { font_size: FontSize::Px(18.0), ..default() },
            ));
            panel.spawn((
                ConfigInfo,
                Text::new(""),
                TextColor(Color::srgb(0.8, 0.8, 0.8)),
                TextFont { font_size: FontSize::Px(12.0), ..default() },
            ));

            panel.spawn((
                Text::new("Recipe"),
                TextColor(Color::WHITE),
                TextFont { font_size: FontSize::Px(16.0), ..default() },
            ));

            panel.spawn((
                RecipePanel,
                Interaction::default(),
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)),
                Node {
                    width: Val::Percent(90.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
                    padding: UiRect::all(Val::Px(6.0)),
                    ..default()
                },
            ))
            .with_children(|list| {
                let Some(entity) = target.0 else { return };

                for &recipe in tile.tile_type.def().processor {
                    let names: Vec<_> = recipe.outputs.iter().map(|(item, _)| item.def().name).collect();

                    list.spawn((
                        RecipeButton(recipe),
                        Button,
                        Interaction::default(),
                        Node { padding: UiRect::all(Val::Px(6.0)), ..default() },
                        BackgroundColor(Color::srgb(0.25, 0.25, 0.3)),
                    ))
                        .observe(
                            move |_: On<Activate>, mut machines: Query<(&mut Processor, &mut Inventory)>| {
                                let Ok((mut processor, mut inv)) = machines.get_mut(entity) else { return };
                                processor.recipe = recipe;
                                processor.progress = 0.0;
                                inv.input.clear(); // leftover ingredients are discarded
                            },
                        )
                        .with_children(|button| {
                            button.spawn((Text::new(names.join(", ")), TextColor(Color::WHITE)));
                        });
                }
            });

            panel
                .spawn((
                    Button,
                    Interaction::default(),
                    Node { justify_content: JustifyContent::Center, padding: UiRect::all(Val::Px(6.0)), ..default() },
                    BackgroundColor(Color::srgb(0.25, 0.25, 0.3)),
                ))
                .observe(|_: On<Activate>, mut target: ResMut<ConfigTarget>| {
                    target.0 = None;
                })
                .with_children(|button| {
                    button.spawn((Text::new("Close"), TextColor(Color::WHITE)));
                });
        });
}

// Update config panel info
pub fn update_info(
    mut target: ResMut<ConfigTarget>,
    tiles: Query<(&Tile, Option<&Processor>, Option<&Producer>, Option<&Inventory>)>,
    mut text: Single<&mut Text, With<ConfigInfo>>,
) {
    let Some(entity) = target.0 else {
        return;
    };
    let Ok((tile, processor, producer, inventory)) = tiles.get(entity) else {
        target.0 = None; // tile no longer exists
        return;
    };

    let mut info = format!("Facing: {:?}", tile.rotation);
    if let Some(p) = producer {
        info += &format!("\nProduces: {}", p.item.def().name);
    }
    if let Some(p) = processor {
        info += &format!("\nProgress: {:.1} / {:.1}s", p.progress, p.recipe.craft_time);
    }
    if let Some(inv) = inventory {
        for (item, n) in &inv.input {
            info += &format!("\nIn: {n}x {}", item.def().name);
        }
        for (item, n) in &inv.output {
            info += &format!("\nOut: {n}x {}", item.def().name);
        }
    }
    text.0 = info;
}

pub fn highlight_recipes(
    target: Res<ConfigTarget>,
    machines: Query<&Processor>,
    mut buttons: Query<(&RecipeButton, &mut BackgroundColor)>,
) {
    let Some(processor) = target.0.and_then(|e| machines.get(e).ok()) else {
        return;
    };

    for (button, mut color) in &mut buttons {
        let selected = button.0.inputs == processor.recipe.inputs
            && button.0.outputs == processor.recipe.outputs;

        let button_color = Color::srgb(1.0, 0.6, 0.0);

        color.0 = if selected {
            button_color
        } else {
            dimmed(button_color)
        };
    }
}