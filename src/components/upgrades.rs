use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Types of upgrades the player can choose
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UpgradeType {
    // Basic Stats
    FireRate,
    ProjectileDamage,
    MultiShot,
    MovementSpeed,
    MaxHealth,
    ProjectileSpeed,

    // Advanced Projectile Behaviors
    HomingShots,     // Projectiles slowly home towards enemies
    ExplosiveRounds, // Projectiles explode on impact, dealing area damage
    PiercingShots,   // Projectiles pierce through multiple enemies
    SplitShots,      // Projectiles split into 3 on impact
    ChainLightning,  // Lightning chains between enemies

    // Utility
    Shield,          // Regenerating shield
    DashAbility,     // Quick dash ability
}

impl UpgradeType {
    /// Get all upgrade types for random selection
    pub fn all() -> Vec<UpgradeType> {
        vec![
            // Basic upgrades (more common)
            UpgradeType::FireRate,
            UpgradeType::ProjectileDamage,
            UpgradeType::MultiShot,
            UpgradeType::MovementSpeed,
            UpgradeType::MaxHealth,
            UpgradeType::ProjectileSpeed,
            // Advanced upgrades (less common)
            UpgradeType::HomingShots,
            UpgradeType::ExplosiveRounds,
            UpgradeType::PiercingShots,
            UpgradeType::SplitShots,
            UpgradeType::ChainLightning,
            UpgradeType::Shield,
            UpgradeType::DashAbility,
        ]
    }

    /// Display name for UI
    pub fn name(&self) -> &'static str {
        match self {
            UpgradeType::FireRate => "Fire Rate",
            UpgradeType::ProjectileDamage => "Damage",
            UpgradeType::MultiShot => "Multi-Shot",
            UpgradeType::MovementSpeed => "Speed",
            UpgradeType::MaxHealth => "Health",
            UpgradeType::ProjectileSpeed => "Bullet Speed",
            UpgradeType::HomingShots => "Homing Missiles",
            UpgradeType::ExplosiveRounds => "Explosive Rounds",
            UpgradeType::PiercingShots => "Piercing Shots",
            UpgradeType::SplitShots => "Split Shot",
            UpgradeType::ChainLightning => "Chain Lightning",
            UpgradeType::Shield => "Energy Shield",
            UpgradeType::DashAbility => "Dash",
        }
    }

    /// Description for UI
    pub fn description(&self) -> &'static str {
        match self {
            UpgradeType::FireRate => "+20% fire rate",
            UpgradeType::ProjectileDamage => "+25% damage",
            UpgradeType::MultiShot => "+1 projectile",
            UpgradeType::MovementSpeed => "+15% move speed",
            UpgradeType::MaxHealth => "+20 max health",
            UpgradeType::ProjectileSpeed => "+15% bullet speed",
            UpgradeType::HomingShots => "Projectiles track enemies",
            UpgradeType::ExplosiveRounds => "Projectiles explode on impact",
            UpgradeType::PiercingShots => "Shots pierce through enemies",
            UpgradeType::SplitShots => "Projectiles split on impact",
            UpgradeType::ChainLightning => "Lightning arcs between enemies",
            UpgradeType::Shield => "Regenerating energy shield",
            UpgradeType::DashAbility => "Quick dash (Shift+Direction)",
        }
    }

    /// Rarity for weighted random selection
    pub fn rarity(&self) -> f32 {
        match self {
            // Common (higher weight)
            UpgradeType::FireRate | UpgradeType::ProjectileDamage |
            UpgradeType::MovementSpeed | UpgradeType::MaxHealth => 1.0,

            // Uncommon
            UpgradeType::MultiShot | UpgradeType::ProjectileSpeed => 0.7,

            // Rare (lower weight)
            UpgradeType::HomingShots | UpgradeType::ExplosiveRounds |
            UpgradeType::PiercingShots | UpgradeType::SplitShots => 0.4,

            // Very Rare
            UpgradeType::ChainLightning | UpgradeType::Shield |
            UpgradeType::DashAbility => 0.2,
        }
    }
}

/// Tracks the player's upgrade levels
#[derive(Resource, Debug, Default)]
pub struct PlayerUpgrades {
    // Basic stats
    pub fire_rate_level: u32,
    pub damage_level: u32,
    pub multi_shot_level: u32,
    pub move_speed_level: u32,
    pub max_health_level: u32,
    pub projectile_speed_level: u32,

    // Advanced behaviors (boolean flags - you either have them or you don't)
    pub has_homing: bool,
    pub has_explosive: bool,
    pub has_piercing: bool,
    pub has_split_shot: bool,
    pub has_chain_lightning: bool,
    pub has_shield: bool,
    pub has_dash: bool,
}

impl PlayerUpgrades {
    pub fn from_persistent(data: &crate::core::persistence::PersistentData) -> Self {
        let mut upgrades = Self::default();
        for (upgrade_type, level) in &data.unlocked_upgrades {
            match upgrade_type {
                UpgradeType::FireRate => upgrades.fire_rate_level = *level,
                UpgradeType::ProjectileDamage => upgrades.damage_level = *level,
                UpgradeType::MultiShot => upgrades.multi_shot_level = *level,
                UpgradeType::MovementSpeed => upgrades.move_speed_level = *level,
                UpgradeType::MaxHealth => upgrades.max_health_level = *level,
                UpgradeType::ProjectileSpeed => upgrades.projectile_speed_level = *level,
                UpgradeType::HomingShots => upgrades.has_homing = *level > 0,
                UpgradeType::ExplosiveRounds => upgrades.has_explosive = *level > 0,
                UpgradeType::PiercingShots => upgrades.has_piercing = *level > 0,
                UpgradeType::SplitShots => upgrades.has_split_shot = *level > 0,
                UpgradeType::ChainLightning => upgrades.has_chain_lightning = *level > 0,
                UpgradeType::Shield => upgrades.has_shield = *level > 0,
                UpgradeType::DashAbility => upgrades.has_dash = *level > 0,
            }
        }
        upgrades
    }
}

impl PlayerUpgrades {
    /// Apply an upgrade, incrementing its level
    pub fn apply(&mut self, upgrade: UpgradeType) {
        match upgrade {
            UpgradeType::FireRate => self.fire_rate_level += 1,
            UpgradeType::ProjectileDamage => self.damage_level += 1,
            UpgradeType::MultiShot => self.multi_shot_level += 1,
            UpgradeType::MovementSpeed => self.move_speed_level += 1,
            UpgradeType::MaxHealth => self.max_health_level += 1,
            UpgradeType::ProjectileSpeed => self.projectile_speed_level += 1,
            UpgradeType::HomingShots => self.has_homing = true,
            UpgradeType::ExplosiveRounds => self.has_explosive = true,
            UpgradeType::PiercingShots => self.has_piercing = true,
            UpgradeType::SplitShots => self.has_split_shot = true,
            UpgradeType::ChainLightning => self.has_chain_lightning = true,
            UpgradeType::Shield => self.has_shield = true,
            UpgradeType::DashAbility => self.has_dash = true,
        }
        info!("[UPGRADE] Applied {:?}, now level {}", upgrade, self.get_level(upgrade));
    }

    /// Get the current level of an upgrade
    pub fn get_level(&self, upgrade: UpgradeType) -> u32 {
        match upgrade {
            UpgradeType::FireRate => self.fire_rate_level,
            UpgradeType::ProjectileDamage => self.damage_level,
            UpgradeType::MultiShot => self.multi_shot_level,
            UpgradeType::MovementSpeed => self.move_speed_level,
            UpgradeType::MaxHealth => self.max_health_level,
            UpgradeType::ProjectileSpeed => self.projectile_speed_level,
            UpgradeType::HomingShots => if self.has_homing { 1 } else { 0 },
            UpgradeType::ExplosiveRounds => if self.has_explosive { 1 } else { 0 },
            UpgradeType::PiercingShots => if self.has_piercing { 1 } else { 0 },
            UpgradeType::SplitShots => if self.has_split_shot { 1 } else { 0 },
            UpgradeType::ChainLightning => if self.has_chain_lightning { 1 } else { 0 },
            UpgradeType::Shield => if self.has_shield { 1 } else { 0 },
            UpgradeType::DashAbility => if self.has_dash { 1 } else { 0 },
        }
    }
    
    // Modifier calculations
    
    /// Fire rate multiplier (higher = faster)
    pub fn fire_rate_multiplier(&self) -> f32 {
        1.0 + (self.fire_rate_level as f32 * 0.20)
    }
    
    /// Damage multiplier
    pub fn damage_multiplier(&self) -> f32 {
        1.0 + (self.damage_level as f32 * 0.25)
    }
    
    /// Number of extra projectiles
    pub fn extra_projectiles(&self) -> u32 {
        self.multi_shot_level
    }
    
    /// Movement speed multiplier
    pub fn move_speed_multiplier(&self) -> f32 {
        1.0 + (self.move_speed_level as f32 * 0.15)
    }
    
    /// Bonus max health
    pub fn bonus_health(&self) -> f32 {
        self.max_health_level as f32 * 20.0
    }
    
    /// Projectile speed multiplier
    pub fn projectile_speed_multiplier(&self) -> f32 {
        1.0 + (self.projectile_speed_level as f32 * 0.15)
    }
}
