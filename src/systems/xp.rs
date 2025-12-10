use bevy::prelude::*;

use crate::{
    components::{

        xp::PlayerXp,
    },
    core::{
        resources::schedule::InGameSet,
        state::GameState,
    },
    entities::asteroids::Asteroid,
    systems::scoring::Scored,
};

pub struct XpPlugin;

impl Plugin for XpPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerXp>()
            .add_systems(
                Update,
                award_xp_for_kills
                    .in_set(InGameSet::EntityUpdates)
                    .after(crate::systems::scoring::award_points_for_destroyed_asteroids)
                    .run_if(in_state(GameState::InGame)),
            )
            .add_systems(
                Update,
                check_level_up
                    .after(award_xp_for_kills)
                    .run_if(in_state(GameState::InGame)),
            );
    }
}

/// Award XP when asteroids or enemies are destroyed (works alongside scoring)
fn award_xp_for_kills(
    mut player_xp: ResMut<PlayerXp>,
    query_asteroids: Query<&Asteroid, With<Scored>>,
    query_enemies: Query<&crate::entities::enemy::Enemy, With<Scored>>,
    mut already_xp: Local<std::collections::HashSet<Entity>>,
    query_entities: Query<Entity, With<Scored>>,
) {
    for entity in query_entities.iter() {
        // Skip if we already gave XP for this entity
        if already_xp.contains(&entity) {
            continue;
        }
        
        // XP from Asteroids
        if let Ok(asteroid) = query_asteroids.get(entity) {
            let xp = asteroid.size.points();
            player_xp.add_xp(xp);
            info!("[XP] +{} XP from {:?} asteroid. Total: {}/{}", 
                xp, asteroid.size, player_xp.current_xp, player_xp.xp_to_next_level());
            already_xp.insert(entity);
        }
        
        // XP from Enemies
        if query_enemies.get(entity).is_ok() {
            let xp = 100; // Enemies give 100 XP
            player_xp.add_xp(xp);
            info!("[XP] +{} XP from Enemy. Total: {}/{}", 
                xp, player_xp.current_xp, player_xp.xp_to_next_level());
            already_xp.insert(entity);
        }
    }
    
    // Clean up old entities from the set
    already_xp.retain(|e| query_entities.get(*e).is_ok());
}

/// Check if player has leveled up and transition to LevelUp state
fn check_level_up(
    player_xp: Res<PlayerXp>,
    mut next_state: ResMut<NextState<GameState>>,
    mut last_level: Local<u32>,
) {
    // Initialize last_level on first run
    if *last_level == 0 {
        *last_level = player_xp.level;
    }
    
    // Check if we leveled up
    if player_xp.level > *last_level {
        info!("[LEVEL UP] Entering upgrade selection!");
        *last_level = player_xp.level;
        next_state.set(GameState::LevelUp);
    }
}
