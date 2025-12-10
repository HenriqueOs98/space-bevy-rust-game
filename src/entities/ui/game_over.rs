use bevy::prelude::*;

use crate::{
    components::{score::Score, lives::DeathStats},
    core::state::GameState,
};

#[derive(Component)]
pub struct GameOverRoot;

pub struct GameOverPlugin;

#[derive(Component)]
pub struct MainMenuButton;

impl Plugin for GameOverPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::GameOver), spawn_game_over_screen)
            .add_systems(OnExit(GameState::GameOver), despawn_game_over_screen)
            .add_systems(
                Update,
                handle_game_over_interactions.run_if(in_state(GameState::GameOver)),
            );
    }
}

fn spawn_game_over_screen(
    mut commands: Commands,
    death_stats: Res<DeathStats>,
    mut persistent_data: ResMut<crate::core::persistence::PersistentData>,
) {
    // Calculate credits earned (10% of score)
    let credits_earned = (death_stats.final_score as f32 * 0.1).ceil() as u32;
    persistent_data.credits += credits_earned;

    // Save data immediately
    crate::core::persistence::save_data_explicit(&persistent_data);

    // Format time survived
    let minutes = (death_stats.time_survived / 60.0) as u32;
    let seconds = (death_stats.time_survived % 60.0) as u32;
    let time_text = if minutes > 0 {
        format!("{}m {}s", minutes, seconds)
    } else {
        format!("{}s", seconds)
    };

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(20.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.9)),
            GameOverRoot,
        ))
        .with_children(|parent| {
            // Game Over title
            parent.spawn((
                Text::new("DESTROYED"),
                TextFont {
                    font_size: 80.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.2, 0.2)),
            ));

            // Death Cause
            if let Some(cause) = death_stats.cause {
                parent.spawn((
                    Text::new(format!("Cause: {}", cause.display_name())),
                    TextFont {
                        font_size: 32.0,
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 0.6, 0.3)),
                    Node {
                        margin: UiRect::bottom(Val::Px(20.0)),
                        ..default()
                    },
                ));

                parent.spawn((
                    Text::new(cause.description()),
                    TextFont {
                        font_size: 24.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.7, 0.7, 0.7)),
                    Node {
                        margin: UiRect::bottom(Val::Px(30.0)),
                        ..default()
                    },
                ));
            }

            // Stats Section
            parent.spawn((
                Text::new("═══ MISSION STATS ═══"),
                TextFont {
                    font_size: 36.0,
                    ..default()
                },
                TextColor(Color::srgb(0.5, 0.8, 1.0)),
                Node {
                    margin: UiRect::bottom(Val::Px(15.0)),
                    ..default()
                },
            ));

            // Final score
            parent.spawn((
                Text::new(format!("Final Score: {}", death_stats.final_score)),
                TextFont {
                    font_size: 28.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));

            // Time Survived
            parent.spawn((
                Text::new(format!("Time Survived: {}", time_text)),
                TextFont {
                    font_size: 28.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));

            // Credits Earned
            parent.spawn((
                Text::new(format!("Credits Earned: +{}", credits_earned)),
                TextFont {
                    font_size: 36.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.8, 0.0)), // Gold color
            ));

            // Restart Button
            parent
                .spawn((
                    Button,
                    Node {
                        width: Val::Px(200.0),
                        height: Val::Px(65.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        margin: UiRect::top(Val::Px(20.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.15, 0.15, 0.15)),
                    GameOverButton::Restart,
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Text::new("RESTART"),
                        TextFont {
                            font_size: 33.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });

            // Main Menu Button
            parent
                .spawn((
                    Button,
                    Node {
                        width: Val::Px(200.0),
                        height: Val::Px(65.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.15, 0.15, 0.15)),
                    GameOverButton::MainMenu,
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Text::new("MAIN MENU"),
                        TextFont {
                            font_size: 33.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
        });
}

fn handle_game_over_interactions(
    mut commands: Commands,
    mut next_state: ResMut<NextState<GameState>>,
    mut interaction_query: Query<
        (&Interaction, &GameOverButton, &mut BackgroundColor),
        (Changed<Interaction>, With<Button>),
    >,
    persistent_data: Res<crate::core::persistence::PersistentData>,
) {
    for (interaction, button, mut color) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Pressed => {
                match button {
                    GameOverButton::Restart => {
                        // Reset resources
                        commands.insert_resource(crate::components::score::Score::default());
                        commands.insert_resource(crate::components::lives::Lives::default());
                        commands.insert_resource(crate::components::xp::PlayerXp::default());
                        commands.insert_resource(crate::components::upgrades::PlayerUpgrades::from_persistent(&persistent_data));
                        next_state.set(GameState::InGame);
                    }
                    GameOverButton::MainMenu => {
                        next_state.set(GameState::MainMenu);
                    }
                }
                *color = BackgroundColor(Color::srgb(0.35, 0.75, 0.35));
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

fn despawn_game_over_screen(mut commands: Commands, query: Query<Entity, With<GameOverRoot>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}
