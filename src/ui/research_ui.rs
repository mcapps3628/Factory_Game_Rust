use bevy::prelude::*;
use bevy::ui_widgets::Button;
use crate::research_system::{ResearchDef, ResearchType};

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
    Test1,
    Test2,
    Test3,
}

impl ResearchButtons {
    pub const ALL: [Self; 3] = [
        Self::Test1,
        Self::Test2,
        Self::Test3,
    ];

    pub const fn def(self) -> ResearchButtonDef {
        match self {
            Self::Test1 => ResearchButtonDef {
                research_type: None, //TODO: Replace with Some(ResearchType::...)
                location: IVec2::new(1, 1),
            },
            Self::Test2 => ResearchButtonDef {
                research_type: None,
                location: IVec2::new(2, 1),
            },
            Self::Test3 => ResearchButtonDef {
                research_type: None,
                location: IVec2::new(3, 2),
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
        Node {
            display: Display::Grid,
            width: Val::Percent(90.0),
            height: Val::Percent(90.0),
            grid_template_columns: RepeatedGridTrack::flex(8, 1.0),
            grid_template_rows: RepeatedGridTrack::flex(4, 1.0),
            column_gap: Val::Px(12.0),
            row_gap: Val::Px(12.0),
            padding: UiRect::all(Val::Px(16.0)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.15, 0.15, 0.15)),
    ))
        .with_children(|parent| {
            for button in ResearchButtons::ALL {
                //TODO: Add button
                let def = button.def();

                parent.spawn((
                    Button,
                    ResearchButton(def),
                    Node {
                        grid_column: GridPlacement::start(button.def().location.x as i16),
                        grid_row: GridPlacement::start(button.def().location.y as i16),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.25, 0.25, 0.3)),
                ))
                    .with_children(|button_parent| {
                        //TODO: Spawn text
                    });
            }
        });
}

pub fn toggle_research_ui(
    input: Res<ButtonInput<KeyCode>>,
    mut node: Single<&mut Node, With<ResearchNode>>,
) {
    if !input.just_pressed(KeyCode::KeyE) {
        return;
    }

    node.display = match node.display {
        Display::None => Display::Grid,
        _ => Display::None,
    };
}