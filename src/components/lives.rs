use bevy::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DeathCause {
    Asteroid,
    Enemy,
    EnemyMissile,
    Collision,
    Unknown,
}

impl DeathCause {
    pub fn display_name(&self) -> &'static str {
        match self {
            DeathCause::Asteroid => "Asteroid Impact",
            DeathCause::Enemy => "Enemy Ship",
            DeathCause::EnemyMissile => "Enemy Fire",
            DeathCause::Collision => "Collision",
            DeathCause::Unknown => "Unknown Cause",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            DeathCause::Asteroid => "Destroyed by asteroid collision",
            DeathCause::Enemy => "Shot down by an enemy ship",
            DeathCause::EnemyMissile => "Eliminated by enemy projectile",
            DeathCause::Collision => "Critical collision damage",
            DeathCause::Unknown => "Ship destroyed",
        }
    }
}

#[derive(Resource, Debug, Default)]
pub struct DeathStats {
    pub cause: Option<DeathCause>,
    pub final_score: u32,
    pub enemies_killed: u32,
    pub asteroids_destroyed: u32,
    pub time_survived: f32,
}

impl DeathStats {
    pub fn record_death(&mut self, cause: DeathCause) {
        self.cause = Some(cause);
    }
}
