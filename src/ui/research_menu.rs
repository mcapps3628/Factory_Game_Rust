use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};
use crate::research_system::{ResearchDef, ResearchType, Researched, SelectedResearch};
use crate::research_system::ResearchType::*;

#[derive(Component)]
pub struct ResearchNode;

#[derive(Component)]
pub struct ResearchButton(pub ResearchButtonDef);

pub struct ResearchButtonDef {
    pub research_type: Option<ResearchType>,
    pub location: IVec2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResearchButtons {
    BasicLogistics,
    Test2,
    Test3,
}

impl ResearchButtons {
    pub const ALL: [Self; 3] = [
        Self::BasicLogistics,
        Self::Test2,
        Self::Test3,
    ];

    pub const fn def(self) -> ResearchButtonDef {
        match self {
            Self::BasicLogistics => ResearchButtonDef {
                research_type: Some(BasicProcessing),
                location: IVec2::new(1, 3), //Values have to be over 0
            },
            Self::Test2 => ResearchButtonDef {
                research_type: None,
                location: IVec2::new(2, 2),
            },
            Self::Test3 => ResearchButtonDef {
                research_type: None,
                location: IVec2::new(2, 4),
            },
        }
    }
}

pub fn spawn_research_ui(
    mut commands: Commands,
) {
    commands.spawn((
        ResearchNode,
        Interaction::default(),
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)),
        Node {
            display: Display::None,
            width: Val::Percent(90.0),
            height: Val::Percent(90.0),
            margin: UiRect::all(Val::Auto),
            grid_template_columns: RepeatedGridTrack::flex(4, 1.0),
            grid_template_rows: RepeatedGridTrack::flex(5, 1.0),
            column_gap: Val::Px(12.0),
            row_gap: Val::Px(12.0),
            padding: UiRect::all(Val::Px(16.0)),
            ..default()
        },
    ))
        .with_children(|parent| {
            for button in ResearchButtons::ALL {
                let def = button.def();

                let research_type = def.research_type;

                // Safely unwrap title
                let title = match def.research_type {
                    Some(research) => research.def().name,
                    None => "None",
                };

                // Cost Text
                let cost = match def.research_type {
                    Some(research) => {
                        let items = research.def().items;
                        if items.is_empty() {
                            "Free".to_string()
                        } else {
                            items
                                .iter()
                                .map(|(item, count)| format!("{count}x {item:?}"))
                                .collect::<Vec<_>>()
                                .join("\n")
                        }
                    }
                    None => "Free".to_string(),
                };

                parent.spawn((
                    Button,
                    ResearchButton(def),
                    Node {
                        grid_column: GridPlacement::start(button.def().location.x as i16),
                        grid_row: GridPlacement::start(button.def().location.y as i16),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.25, 0.25, 0.3)),
                ))
                    .observe(move |_: On<Activate>, mut selected: ResMut<SelectedResearch>| {
                        let Some(research) = research_type else { return };
                        selected.0 = Some(research);
                        
                    })
                    .with_children(|button_parent| {
                        button_parent.spawn((
                            Text::new(title.to_owned()),
                            TextFont {
                                font_size: FontSize::Px(12.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    })
                    .with_children(|button_parent| {
                        button_parent.spawn((
                            Text::new(cost.to_owned()),
                            TextFont {
                                font_size: FontSize::Px(12.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });
            }
        });
}

pub fn toggle_research_ui(
    mut node: Single<&mut Node, With<ResearchNode>>,
) {
    node.display = match node.display {
        Display::None => Display::Grid,
        _ => Display::None,
    };
}

pub fn highlight_research(
    researched: Res<Researched>,
    selected: Res<SelectedResearch>,
    mut buttons: Query<(&ResearchButton, &mut BackgroundColor)>,
) {
    for (button, mut color) in &mut buttons {
        let Some(research) = button.0.research_type else {
            continue;
        };

        color.0 = if researched.is_done(research) {
            Color::srgb(0.3, 0.75, 0.35) // bright green: completed
        } else if selected.0 == Some(research) {
            Color::srgb(0.8, 0.65, 0.2) // yellow: in progress
        } else if researched.can_research(research) {
            Color::srgb(0.25, 0.25, 0.3) // normal: available
        } else {
            Color::srgb(0.12, 0.12, 0.14) // dark: locked
        };
    }
}