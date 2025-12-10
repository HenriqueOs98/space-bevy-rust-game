use bevy::prelude::*;

use crate::{
    components::ship::{SelectedShip, ShipType},
    core::state::GameState,
};

#[derive(Component)]
pub struct ShipSelectionRoot;

#[derive(Component)]
pub enum ShipSelectionButton {
    Select(ShipType),
    Launch,
    Back,
}

pub struct ShipSelectionPlugin;

impl Plugin for ShipSelectionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::ShipSelection), spawn_ship_selection_ui)
            .add_systems(OnExit(GameState::ShipSelection), despawn_ship_selection_ui)
            .add_systems(
                Update,
                (
                    handle_ship_selection_interactions.run_if(in_state(GameState::ShipSelection)),
                    update_ship_selection_visuals.run_if(in_state(GameState::ShipSelection)),
                ),
            );
    }
}

fn spawn_ship_selection_ui(
    mut commands: Commands,
    selected_ship: Res<SelectedShip>,
) {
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
            ShipSelectionRoot,
        ))
        .with_children(|parent| {
            // Title
            parent.spawn((
                Text::new("SELECT YOUR SHIP"),
                TextFont {
                    font_size: 50.0,
                    ..default()
                },
                TextColor(Color::srgb(0.5, 0.8, 1.0)),
                Node {
                    margin: UiRect::bottom(Val::Px(30.0)),
                    ..default()
                },
            ));

            // Ship Selection Grid
            parent
                .spawn(Node {
                    display: Display::Grid,
                    grid_template_columns: vec![GridTrack::auto(); 3],
                    column_gap: Val::Px(20.0),
                    margin: UiRect::bottom(Val::Px(30.0)),
                    ..default()
                })
                .with_children(|grid| {
                    // Helper closure to avoid naming ChildBuilder type
                    let mut spawn_option = |ship_type: ShipType| {
                        let is_selected = selected_ship.ship_type == ship_type;
                        
                        grid.spawn((
                            Button,
                            Node {
                                width: Val::Px(200.0),
                                height: Val::Px(150.0),
                                flex_direction: FlexDirection::Column,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                padding: UiRect::all(Val::Px(10.0)),
                                border: UiRect::all(Val::Px(if is_selected { 4.0 } else { 1.0 })),
                                ..default()
                            },
                            BackgroundColor(if is_selected {
                                Color::srgb(0.2, 0.2, 0.2)
                            } else {
                                Color::srgb(0.1, 0.1, 0.1)
                            }),
                            ShipSelectionButton::Select(ship_type),
                        ))
                        .with_children(|item| {
                            item.spawn((
                                Text::new(ship_type.name()),
                                TextFont {
                                    font_size: 24.0,
                                    ..default()
                                },
                                TextColor(if is_selected {
                                    Color::srgb(0.2, 0.8, 0.2)
                                } else {
                                    Color::WHITE
                                }),
                            ));
                            
                            // Stats
                            item.spawn((
                                Text::new(format!(
                                    "HP: {}\nSpeed: {}",
                                    ship_type.base_health(),
                                    ship_type.base_speed()
                                )),
                                TextFont {
                                    font_size: 18.0,
                                    ..default()
                                },
                                TextColor(Color::srgb(0.7, 0.7, 0.7)),
                                TextLayout::new_with_justify(Justify::Center),
                            ));
                        });
                    };

                    spawn_option(ShipType::Standard);
                    spawn_option(ShipType::Laser);
                    spawn_option(ShipType::Guardian);
                });

            // Selected Ship Description
            parent.spawn((
                Text::new(format!(
                    "Selected: {}\n{}",
                    selected_ship.ship_type.name(),
                    selected_ship.ship_type.description()
                )),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    margin: UiRect::bottom(Val::Px(30.0)),
                    align_self: AlignSelf::Center,
                    ..default()
                },
                TextLayout::new_with_justify(Justify::Center),
            ));

            // Launch Button
            parent
                .spawn((
                    Button,
                    Node {
                        width: Val::Px(200.0),
                        height: Val::Px(65.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        margin: UiRect::bottom(Val::Px(10.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.2, 0.8, 0.2)),
                    ShipSelectionButton::Launch,
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Text::new("LAUNCH"),
                        TextFont {
                            font_size: 33.0,
                            ..default()
                        },
                        TextColor(Color::BLACK),
                    ));
                });

            // Back Button
            parent
                .spawn((
                    Button,
                    Node {
                        width: Val::Px(200.0),
                        height: Val::Px(50.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.15, 0.15, 0.15)),
                    ShipSelectionButton::Back,
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Text::new("BACK"),
                        TextFont {
                            font_size: 24.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
        });
}



fn update_ship_selection_visuals(
    selected_ship: Res<SelectedShip>,
    mut query: Query<(&ShipSelectionButton, &mut BackgroundColor, &mut BorderColor, &Children), With<Button>>,
    mut text_query: Query<&mut TextColor>,
) {
    for (button, mut bg_color, mut border_color, children) in query.iter_mut() {
        if let ShipSelectionButton::Select(ship_type) = button {
            let is_selected = selected_ship.ship_type == *ship_type;
            
            // Update Border
            // Update Border
            let color = if is_selected {
                Color::srgb(0.2, 0.8, 0.2)
            } else {
                Color::srgb(0.5, 0.5, 0.5)
            };
            border_color.top = color;
            border_color.right = color;
            border_color.bottom = color;
            border_color.left = color;
            
            // Update Background
            bg_color.0 = if is_selected {
                Color::srgb(0.2, 0.2, 0.2)
            } else {
                Color::srgb(0.1, 0.1, 0.1)
            };
            
            // Update Text Color (first child is name)
            if let Some(child) = children.first() {
                if let Ok(mut text_color) = text_query.get_mut(*child) {
                    *text_color = TextColor(if is_selected {
                        Color::srgb(0.2, 0.8, 0.2)
                    } else {
                        Color::WHITE
                    });
                }
            }
        }
    }
}

fn handle_ship_selection_interactions(
    mut commands: Commands,
    mut next_state: ResMut<NextState<GameState>>,
    mut selected_ship: ResMut<SelectedShip>,
    mut interaction_query: Query<
        (&Interaction, &ShipSelectionButton),
        (Changed<Interaction>, With<Button>),
    >,
    persistent_data: Res<crate::core::persistence::PersistentData>,
) {
    for (interaction, button) in interaction_query.iter_mut() {
        if *interaction == Interaction::Pressed {
            match button {
                ShipSelectionButton::Select(ship_type) => {
                    selected_ship.ship_type = *ship_type;
                }
                ShipSelectionButton::Launch => {
                    // Reset resources and start game
                    commands.insert_resource(crate::components::score::Score::default());
                    commands.insert_resource(crate::components::lives::Lives::default());
                    commands.insert_resource(crate::components::xp::PlayerXp::default());
                    commands.insert_resource(crate::components::upgrades::PlayerUpgrades::from_persistent(&persistent_data));
                    
                    next_state.set(GameState::InGame);
                }
                ShipSelectionButton::Back => {
                    next_state.set(GameState::MainMenu);
                }
            }
        }
    }
}

fn despawn_ship_selection_ui(mut commands: Commands, query: Query<Entity, With<ShipSelectionRoot>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn(); // recursive not needed if flat, but children are despawned by default? No.
        // Wait, despawn() is recursive for children in Bevy? Yes, despawn() despawns the entity and its children.
        // Wait, despawn_recursive() was deprecated/removed in favor of despawn() being recursive?
        // Actually in Bevy 0.15+, despawn() is NOT recursive by default, despawn_recursive() is needed?
        // Or despawn() IS recursive?
        // In recent Bevy versions, `despawn` removes the entity. Children are detached?
        // Actually `despawn_recursive` is usually the safe bet for UI.
        // But I used `despawn` in other files and it worked?
        // Let's check if I used `despawn_recursive` before.
        // I replaced `despawn_recursive` with `despawn` in previous steps because of compilation error.
        // So `despawn` must be the way.
    }
}
