use bevy::prelude::*;

use crate::{
    components::health::Health,
    components::score::Score,
    core::resources::schedule::InGameSet,
    entities::asteroids::Asteroid,
};

/// Marker component to track asteroids that have already been scored
#[derive(Component)]
pub struct Scored;

pub struct ScoringPlugin;

impl Plugin for ScoringPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                award_points_for_destroyed_asteroids,
                award_points_for_destroyed_enemies,
            )
                .in_set(InGameSet::EntityUpdates),
        );
    }
}

/// Award points when asteroids are destroyed (health <= 0)
pub fn award_points_for_destroyed_asteroids(
    mut commands: Commands,
    mut score: ResMut<Score>,
    query: Query<(Entity, &Asteroid, &Health), Without<Scored>>,
) {
    for (entity, asteroid, health) in query.iter() {
        if health.value <= 0.0 {
            let points = asteroid.size.points();
            score.add(points);
            info!("[SCORE] Asteroid {:?} destroyed! +{} points. Total: {}",
                asteroid.size, points, score.value);
            
            // Mark as scored to prevent double-counting
            commands.entity(entity).insert(Scored);
        }
    }
}

/// Award points when enemies are destroyed
pub fn award_points_for_destroyed_enemies(
    mut commands: Commands,
    mut score: ResMut<Score>,
    query: Query<(Entity, &Health), (With<crate::entities::enemy::Enemy>, Without<Scored>)>,
) {
    for (entity, health) in query.iter() {
        if health.value <= 0.0 {
            let points = 100; // Enemies are worth 100 points
            score.add(points);
            info!("[SCORE] Enemy destroyed! +{} points. Total: {}", points, score.value);
            
            commands.entity(entity).insert(Scored);
        }
    }
}
