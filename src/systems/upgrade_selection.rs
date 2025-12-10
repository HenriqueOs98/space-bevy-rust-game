use bevy::prelude::*;
use rand::seq::IteratorRandom;

use crate::{
    components::upgrades::{PlayerUpgrades, UpgradeType},
    core::state::GameState,
};

/// Marker component for the upgrade selection UI
#[derive(Component)]
struct UpgradeUI;

/// Marker for individual upgrade option buttons
#[derive(Component)]
struct UpgradeOption(usize); // 0, 1, or 2

/// Resource to store the current upgrade choices
#[derive(Resource)]
struct UpgradeChoices(Vec<UpgradeType>);

pub struct UpgradeSelectionPlugin;

impl Plugin for UpgradeSelectionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerUpgrades>()
            .add_systems(OnEnter(GameState::LevelUp), spawn_upgrade_ui)
            .add_systems(OnExit(GameState::LevelUp), despawn_upgrade_ui)
            .add_systems(
                Update,
                handle_upgrade_selection.run_if(in_state(GameState::LevelUp)),
            );
    }
}

fn spawn_upgrade_ui(
    mut commands: Commands,
) {
    // Pick 3 random upgrades
    let all_upgrades = UpgradeType::all();
    let mut rng = rand::rng();
    let choices: Vec<UpgradeType> = all_upgrades
        .iter()
        .choose_multiple(&mut rng, 3)
        .into_iter()
        .cloned()
        .collect();
    
    info!("[UPGRADE UI] Showing choices: {:?}", choices);
    
    commands.insert_resource(UpgradeChoices(choices.clone()));
    
    // Root UI node
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)),
            UpgradeUI,
        ))
        .with_children(|parent| {
            // Title
            parent.spawn((
                Text::new("LEVEL UP!"),
                TextFont {
                    font_size: 60.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.84, 0.0)), // Gold
                Node {
                    margin: UiRect::bottom(Val::Px(40.0)),
                    ..default()
                },
            ));
            
            // Subtitle
            parent.spawn((
                Text::new("Choose an upgrade (press 1, 2, or 3)"),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    margin: UiRect::bottom(Val::Px(30.0)),
                    ..default()
                },
            ));
            
            // Upgrade options container
            parent
                .spawn(Node {
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(30.0),
                    ..default()
                })
                .with_children(|row| {
                    for (i, upgrade) in choices.iter().enumerate() {
                        // Upgrade card
                        row.spawn((
                            Node {
                                width: Val::Px(200.0),
                                height: Val::Px(150.0),
                                flex_direction: FlexDirection::Column,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                padding: UiRect::all(Val::Px(20.0)),
                                border: UiRect::all(Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.15, 0.15, 0.25)),
                            // BorderColor removed to fix compile error
                            UpgradeOption(i),
                        ))
                        .with_children(|card| {
                            // Key prompt
                            card.spawn((
                                Text::new(format!("[{}]", i + 1)),
                                TextFont {
                                    font_size: 32.0,
                                    ..default()
                                },
                                TextColor(Color::srgb(0.5, 0.8, 1.0)),
                                Node {
                                    margin: UiRect::bottom(Val::Px(10.0)),
                                    ..default()
                                },
                            ));
                            
                            // Upgrade name
                            card.spawn((
                                Text::new(upgrade.name()),
                                TextFont {
                                    font_size: 24.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                                Node {
                                    margin: UiRect::bottom(Val::Px(8.0)),
                                    ..default()
                                },
                            ));
                            
                            // Upgrade description
                            card.spawn((
                                Text::new(upgrade.description()),
                                TextFont {
                                    font_size: 16.0,
                                    ..default()
                                },
                                TextColor(Color::srgb(0.7, 0.7, 0.7)),
                            ));
                        });
                    }
                });
        });
}

fn handle_upgrade_selection(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    choices: Res<UpgradeChoices>,
    mut upgrades: ResMut<PlayerUpgrades>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let selected = if keyboard_input.just_pressed(KeyCode::Digit1) || keyboard_input.just_pressed(KeyCode::Numpad1) {
        Some(0)
    } else if keyboard_input.just_pressed(KeyCode::Digit2) || keyboard_input.just_pressed(KeyCode::Numpad2) {
        Some(1)
    } else if keyboard_input.just_pressed(KeyCode::Digit3) || keyboard_input.just_pressed(KeyCode::Numpad3) {
        Some(2)
    } else {
        None
    };
    
    if let Some(index) = selected {
        if let Some(upgrade) = choices.0.get(index) {
            upgrades.apply(*upgrade);
            info!("[UPGRADE] Selected {:?}", upgrade);
            next_state.set(GameState::InGame);
        }
    }
}

fn despawn_upgrade_ui(
    mut commands: Commands,
    query: Query<Entity, With<UpgradeUI>>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
    info!("[UPGRADE UI] Despawned upgrade selection UI");
}
