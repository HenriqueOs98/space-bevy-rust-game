use bevy::prelude::*;

/// XP required to reach a given level: 50 * level
pub fn xp_for_level(level: u32) -> u32 {
    50 * level
}

/// Player XP and Level tracking
#[derive(Resource, Debug)]
pub struct PlayerXp {
    pub current_xp: u32,
    pub level: u32,
}

impl Default for PlayerXp {
    fn default() -> Self {
        Self {
            current_xp: 0,
            level: 1,
        }
    }
}

impl PlayerXp {
    /// Add XP and return true if player leveled up
    pub fn add_xp(&mut self, amount: u32) -> bool {
        self.current_xp += amount;
        let threshold = xp_for_level(self.level);
        
        if self.current_xp >= threshold {
            self.current_xp -= threshold;
            self.level += 1;
            info!("[LEVEL UP] Now level {}! XP reset, need {} for next level", 
                self.level, xp_for_level(self.level));
            true
        } else {
            false
        }
    }
    
    /// Get XP needed for next level
    pub fn xp_to_next_level(&self) -> u32 {
        xp_for_level(self.level)
    }
    
    /// Get progress as percentage (0.0 - 1.0)
    pub fn progress(&self) -> f32 {
        self.current_xp as f32 / self.xp_to_next_level() as f32
    }
}
