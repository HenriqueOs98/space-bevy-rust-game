use bevy::prelude::*;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ShipType {
    #[default]
    Standard, // Missile
    Laser,    // Laser Beam
    Guardian, // Shield
}

impl ShipType {
    pub fn name(&self) -> &'static str {
        match self {
            ShipType::Standard => "Interceptor",
            ShipType::Laser => "Photon",
            ShipType::Guardian => "Guardian",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            ShipType::Standard => "Balanced stats. Fires missiles.",
            ShipType::Laser => "High speed. Fires instant lasers.",
            ShipType::Guardian => "High health. Equipped with a shield.",
        }
    }
    
    pub fn base_health(&self) -> f32 {
        match self {
            ShipType::Standard => 100.0,
            ShipType::Laser => 75.0,
            ShipType::Guardian => 150.0,
        }
    }
    
    pub fn base_speed(&self) -> f32 {
        match self {
            ShipType::Standard => 25.0,
            ShipType::Laser => 35.0,
            ShipType::Guardian => 20.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum WeaponType {
    #[default]
    Missile,
    Laser,
}

#[derive(Resource, Debug, Default)]
pub struct SelectedShip {
    pub ship_type: ShipType,
}
