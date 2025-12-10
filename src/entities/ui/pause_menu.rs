use bevy::prelude::*;
use crate::core::state::GameState;

pub struct PauseMenuPlugin;

impl Plugin for PauseMenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Paused), spawn_pause_menu)
            .add_systems(OnExit(GameState::Paused), despawn_pause_menu)
            .add_systems(
                Update,
                handle_pause_menu_interactions.run_if(in_state(GameState::Paused)),
            );
    }
}

#[derive(Component)]
struct PauseMenu;

#[derive(Component)]
enum PauseMenuButton {
    Resume,
    MainMenu,
}

fn spawn_pause_menu(mut commands: Commands) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)), // Semi-transparent black overlay
            PauseMenu,
        ))
        .with_children(|parent| {
            // Title
            parent.spawn((
                Text::new("PAUSED"),
                TextFont {
                    font_size: 60.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    margin: UiRect::bottom(Val::Px(50.0)),
                    ..default()
                },
            ));

            // Helper closure to spawn buttons
            let mut spawn_button = |text: &str, action: PauseMenuButton| {
                parent
                    .spawn((
                        Button,
                        Node {
                            width: Val::Px(250.0),
                            height: Val::Px(65.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            margin: UiRect::all(Val::Px(10.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.15, 0.15, 0.15)),
                        action,
                    ))
                    .with_children(|btn_parent| {
                        btn_parent.spawn((
                            Text::new(text),
                            TextFont {
                                font_size: 30.0,
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });
            };

            // Resume Button
            spawn_button("RESUME", PauseMenuButton::Resume);

            // Main Menu Button
            spawn_button("MAIN MENU", PauseMenuButton::MainMenu);
        });
}

fn despawn_pause_menu(mut commands: Commands, query: Query<Entity, With<PauseMenu>>) {
    if let Some(entity) = query.iter().next() {
        commands.entity(entity).despawn();
    }
}

fn handle_pause_menu_interactions(
    mut next_state: ResMut<NextState<GameState>>,
    mut interaction_query: Query<
        (&Interaction, &PauseMenuButton, &mut BackgroundColor),
        (Changed<Interaction>, With<Button>),
    >,
) {
    for (interaction, button, mut color) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Pressed => {
                match button {
                    PauseMenuButton::Resume => {
                        next_state.set(GameState::InGame);
                    }
                    PauseMenuButton::MainMenu => {
                        next_state.set(GameState::MainMenu);
                    }
                }
            }
            Interaction::Hovered => {
                *color = BackgroundColor(Color::srgb(0.25, 0.25, 0.25));
            }
            Interaction::None => {
                *color = BackgroundColor(Color::srgb(0.15, 0.15, 0.15));
            }
        }
    }
}
