use bevy::prelude::*;

use crate::{
    components::{health::Health, lives::Lives, score::Score, xp::PlayerXp},
    core::resources::schedule::InGameSet,
    entities::spaceship::Spaceship,
};

#[derive(Component)]
pub struct HudRoot;

#[derive(Component)]
pub struct ScoreText;

#[derive(Component)]
pub struct HealthText;

#[derive(Component)]
pub struct LivesText;

#[derive(Component)]
pub struct LevelText;

#[derive(Component)]
pub struct XpBar;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_hud)
            .add_systems(
                Update,
                (
                    update_score_text, 
                    update_health_text, 
                    update_lives_text,
                    update_level_text,
                    update_xp_bar
                )
                    .in_set(InGameSet::EntityUpdates),
            );
    }
}

fn spawn_hud(mut commands: Commands) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::all(Val::Px(20.0)),
                ..default()
            },
            HudRoot,
        ))
        .with_children(|parent| {
            // Left side - Score
            parent
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|parent| {
                    parent.spawn((
                        Text::new("SCORE: 0"),
                        TextFont {
                            font_size: 32.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                        ScoreText,
                    ));
                });

            // Center - Level & XP
            parent.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                position_type: PositionType::Absolute,
                left: Val::Percent(0.0),
                right: Val::Percent(0.0),
                top: Val::Px(20.0),
                ..default()
            }).with_children(|center| {
                // Level Text
                center.spawn((
                    Text::new("LEVEL 1"),
                    TextFont {
                        font_size: 24.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.5, 0.8, 1.0)), // Cyan-ish
                    LevelText,
                ));
                
                // XP Bar Background
                center.spawn((
                    Node {
                        width: Val::Px(300.0),
                        height: Val::Px(10.0),
                        margin: UiRect::top(Val::Px(5.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.2, 0.2, 0.2)),
                )).with_children(|bar_bg| {
                    // XP Bar Fill
                    bar_bg.spawn((
                        Node {
                            width: Val::Percent(0.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.0, 0.6, 1.0)), // Blue
                        XpBar,
                    ));
                });
            });

            // Right side - Health & Lives
            parent
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::FlexEnd,
                    ..default()
                })
                .with_children(|parent| {
                    parent.spawn((
                        Text::new("HEALTH: 100"),
                        TextFont {
                            font_size: 32.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.0, 1.0, 0.0)),
                        HealthText,
                    ));
                    parent.spawn((
                        Text::new("LIVES: 3"),
                        TextFont {
                            font_size: 32.0,
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 0.5, 0.0)),
                        LivesText,
                    ));
                });
        });
}

fn update_score_text(score: Res<Score>, mut query: Query<&mut Text, With<ScoreText>>) {
    if score.is_changed() {
        for mut text in query.iter_mut() {
            **text = format!("SCORE: {}", score.value);
        }
    }
}

fn update_health_text(
    spaceship_query: Query<&Health, With<Spaceship>>,
    mut text_query: Query<(&mut Text, &mut TextColor), With<HealthText>>,
) {
    if let Ok(health) = spaceship_query.single() {
        for (mut text, mut color) in text_query.iter_mut() {
            **text = format!("HEALTH: {:.0}", health.value);

            // Change color based on health
            if health.value > 60.0 {
                color.0 = Color::srgb(0.0, 1.0, 0.0); // Green
            } else if health.value > 30.0 {
                color.0 = Color::srgb(1.0, 1.0, 0.0); // Yellow
            } else {
                color.0 = Color::srgb(1.0, 0.0, 0.0); // Red
            }
        }
    }
}

fn update_lives_text(lives: Res<Lives>, mut query: Query<&mut Text, With<LivesText>>) {
    if lives.is_changed() {
        for mut text in query.iter_mut() {
            **text = format!("LIVES: {}", lives.count);
        }
    }
}

fn update_level_text(xp: Res<PlayerXp>, mut query: Query<&mut Text, With<LevelText>>) {
    if xp.is_changed() {
        for mut text in query.iter_mut() {
            **text = format!("LEVEL {}", xp.level);
        }
    }
}

fn update_xp_bar(xp: Res<PlayerXp>, mut query: Query<&mut Node, With<XpBar>>) {
    if xp.is_changed() {
        for mut node in query.iter_mut() {
            node.width = Val::Percent(xp.progress() * 100.0);
        }
    }
}
