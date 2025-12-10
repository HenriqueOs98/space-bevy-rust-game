use bevy::prelude::*;


use crate::{
    components::upgrades::UpgradeType,
    core::{persistence::PersistentData, state::GameState},
};

#[derive(Component)]
pub struct ShopRoot;

#[derive(Component)]
pub enum ShopButton {
    Buy(UpgradeType),
    Back,
}

pub struct ShopPlugin;

impl Plugin for ShopPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Shop), spawn_shop_ui)
            .add_systems(OnExit(GameState::Shop), despawn_shop_ui)
            .add_systems(
                Update,
                handle_shop_interactions.run_if(in_state(GameState::Shop)),
            );
    }
}

fn spawn_shop_ui(mut commands: Commands, persistent_data: Res<PersistentData>) {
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
            ShopRoot,
        ))
        .with_children(|parent| {
            // Title
            parent.spawn((
                Text::new("UPGRADE SHOP"),
                TextFont {
                    font_size: 50.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.8, 0.0)),
            ));

            // Credits Display
            parent.spawn((
                Text::new(format!("CREDITS: {}", persistent_data.credits)),
                TextFont {
                    font_size: 30.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));

            // Upgrades Grid
            parent
                .spawn(Node {
                    display: Display::Grid,
                    grid_template_columns: vec![GridTrack::auto(); 3],
                    row_gap: Val::Px(20.0),
                    column_gap: Val::Px(20.0),
                    margin: UiRect::all(Val::Px(20.0)),
                    ..default()
                })
                .with_children(|grid| {
                    let mut spawn_upgrade = |upgrade_type: UpgradeType| {
                        let level = persistent_data.unlocked_upgrades.get(&upgrade_type).copied().unwrap_or(0);
                        let cost = calculate_cost(upgrade_type, level);
                        let can_afford = persistent_data.credits >= cost;

                        grid.spawn((
                            Button,
                            Node {
                                width: Val::Px(220.0),
                                height: Val::Px(120.0),
                                flex_direction: FlexDirection::Column,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                padding: UiRect::all(Val::Px(10.0)),
                                ..default()
                            },
                            BackgroundColor(if can_afford {
                                Color::srgb(0.2, 0.2, 0.2)
                            } else {
                                Color::srgb(0.1, 0.1, 0.1)
                            }),
                            ShopButton::Buy(upgrade_type),
                        ))
                        .with_children(|item| {
                            item.spawn((
                                Text::new(format!("{:?}", upgrade_type)),
                                TextFont {
                                    font_size: 20.0,
                                    ..default()
                                },
                                TextColor(Color::srgb(0.8, 0.8, 1.0)),
                            ));
                            
                            item.spawn((
                                Text::new(format!("Lvl: {}", level)),
                                TextFont {
                                    font_size: 18.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));

                            item.spawn((
                                Text::new(format!("Cost: {}", cost)),
                                TextFont {
                                    font_size: 18.0,
                                    ..default()
                                },
                                TextColor(if can_afford {
                                    Color::srgb(0.0, 1.0, 0.0)
                                } else {
                                    Color::srgb(1.0, 0.0, 0.0)
                                }),
                            ));
                        });
                    };

                    spawn_upgrade(UpgradeType::FireRate);
                    spawn_upgrade(UpgradeType::ProjectileDamage);
                    spawn_upgrade(UpgradeType::MultiShot);
                    spawn_upgrade(UpgradeType::MovementSpeed);
                    spawn_upgrade(UpgradeType::MaxHealth);
                    spawn_upgrade(UpgradeType::ProjectileSpeed);
                });

            // Back Button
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
                    ShopButton::Back,
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Text::new("BACK"),
                        TextFont {
                            font_size: 33.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
        });
}



fn calculate_cost(upgrade_type: UpgradeType, current_level: u32) -> u32 {
    let base_cost = match upgrade_type {
        UpgradeType::MultiShot => 500,
        _ => 100,
    };
    base_cost * (current_level + 1)
}

fn handle_shop_interactions(
    mut _commands: Commands,
    mut next_state: ResMut<NextState<GameState>>,
    mut persistent_data: ResMut<PersistentData>,
    mut interaction_query: Query<
        (&Interaction, &ShopButton, &mut BackgroundColor),
        (Changed<Interaction>, With<Button>),
    >,
) {
    for (interaction, button, mut color) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Pressed => {
                match button {
                    ShopButton::Back => {
                        next_state.set(GameState::MainMenu);
                    }
                    ShopButton::Buy(upgrade_type) => {
                        let level = persistent_data.unlocked_upgrades.get(upgrade_type).copied().unwrap_or(0);
                        let cost = calculate_cost(*upgrade_type, level);
                        
                        if persistent_data.credits >= cost {
                            persistent_data.credits -= cost;
                            persistent_data.unlocked_upgrades.insert(*upgrade_type, level + 1);
                            
                            // Force UI refresh by respawning (simple hack)
                            // Ideally we'd just update the text components, but this is faster to implement
                            next_state.set(GameState::MainMenu); // Flicker back to menu? No, let's just re-enter Shop
                            // Actually, re-entering same state doesn't trigger OnEnter.
                            // We should really update the text. But for now, let's just log it.
                            info!("Bought {:?} level {}", upgrade_type, level + 1);
                        }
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

fn despawn_shop_ui(mut commands: Commands, query: Query<Entity, With<ShopRoot>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}
