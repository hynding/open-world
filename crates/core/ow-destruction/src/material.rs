//! What things are made of.

/// How a material gives way when it fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Failure {
    /// Breaks at once into many small sharp pieces.
    Shatters,
    /// Breaks into chunks.
    Crumbles,
    /// Bends and dents but stays in one piece.
    Bends,
    /// Splits along its length into a few long pieces.
    Splinters,
    /// Cracks into a few fragments.
    Cracks,
    /// Tears or snaps in two.
    Tears,
}

/// What a thing is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Material {
    /// Window glass.
    Glass,
    /// Reinforced concrete.
    Concrete,
    /// Brick and stone.
    Masonry,
    /// Steel.
    Steel,
    /// Aluminium.
    Aluminium,
    /// Sawn timber.
    Wood,
    /// Plastic.
    Plastic,
    /// Cloth and paper.
    Fabric,
    /// Rope and cable.
    Rope,
    /// Soil and sand.
    Soil,
    /// A living plant: a trunk and its branches.
    Plant,
}

impl Material {
    /// Every material, in the order of their numbers.
    pub const ALL: [Material; 11] = [
        Material::Glass,
        Material::Concrete,
        Material::Masonry,
        Material::Steel,
        Material::Aluminium,
        Material::Wood,
        Material::Plastic,
        Material::Fabric,
        Material::Rope,
        Material::Soil,
        Material::Plant,
    ];

    /// The number the material is stored and sent as.
    pub fn number(self) -> u8 {
        Self::ALL
            .iter()
            .position(|material| *material == self)
            .map_or(0, |index| index as u8)
    }

    /// The material stored as `number`.
    pub fn from_number(number: u8) -> Option<Self> {
        Self::ALL.get(usize::from(number)).copied()
    }

    /// The mass of a cubic metre, in kilograms.
    pub fn density_kg_m3(self) -> f64 {
        match self {
            Material::Glass => 2_500.0,
            Material::Concrete => 2_400.0,
            Material::Masonry => 1_900.0,
            Material::Steel => 7_850.0,
            Material::Aluminium => 2_700.0,
            Material::Wood => 500.0,
            Material::Plastic => 1_050.0,
            Material::Fabric => 300.0,
            Material::Rope => 900.0,
            Material::Soil => 1_600.0,
            Material::Plant => 700.0,
        }
    }

    /// The energy it takes to break a kilogram of it, in joules. These
    /// are tuned so that things fail at believable speeds, not measured:
    /// a car at town speed fells a young tree and stops at a wall.
    pub fn break_energy_j_kg(self) -> f64 {
        match self {
            Material::Glass => 5.0,
            Material::Concrete => 250.0,
            Material::Masonry => 150.0,
            Material::Steel => 2_000.0,
            Material::Aluminium => 900.0,
            Material::Wood => 300.0,
            Material::Plastic => 200.0,
            Material::Fabric => 50.0,
            Material::Rope => 80.0,
            Material::Soil => 30.0,
            Material::Plant => 250.0,
        }
    }

    /// How it gives way.
    pub fn failure(self) -> Failure {
        match self {
            Material::Glass => Failure::Shatters,
            Material::Concrete | Material::Masonry | Material::Soil => Failure::Crumbles,
            Material::Steel | Material::Aluminium => Failure::Bends,
            Material::Wood | Material::Plant => Failure::Splinters,
            Material::Plastic => Failure::Cracks,
            Material::Fabric | Material::Rope => Failure::Tears,
        }
    }

    /// How readily it burns, from 0 for what never does to 1 for what
    /// catches from a spark.
    pub fn fuel(self) -> f64 {
        match self {
            Material::Wood => 0.8,
            Material::Plant => 0.6,
            Material::Fabric => 1.0,
            Material::Rope => 0.7,
            Material::Plastic => 0.5,
            Material::Glass
            | Material::Concrete
            | Material::Masonry
            | Material::Steel
            | Material::Aluminium
            | Material::Soil => 0.0,
        }
    }

    /// True when it burns at all.
    pub fn burns(self) -> bool {
        self.fuel() > 0.0
    }

    /// The share of its strength that heat takes from it when a fire has
    /// burnt all round it, 0 to 1: steel softens and aluminium melts,
    /// though neither burns.
    pub fn heat_weakens(self) -> f64 {
        match self {
            Material::Steel => 0.5,
            Material::Aluminium => 0.9,
            Material::Glass => 0.6,
            _ if self.burns() => 1.0,
            _ => 0.1,
        }
    }

    /// The word for it in a log line.
    pub fn words(self) -> &'static str {
        match self {
            Material::Glass => "glass",
            Material::Concrete => "concrete",
            Material::Masonry => "masonry",
            Material::Steel => "steel",
            Material::Aluminium => "aluminium",
            Material::Wood => "wood",
            Material::Plastic => "plastic",
            Material::Fabric => "fabric",
            Material::Rope => "rope",
            Material::Soil => "soil",
            Material::Plant => "a living plant",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_read_back_and_nothing_else_does() {
        for material in Material::ALL {
            assert_eq!(Material::from_number(material.number()), Some(material));
        }
        assert_eq!(Material::from_number(11), None);
    }

    #[test]
    fn the_table_is_in_a_sensible_order() {
        assert!(Material::Steel.density_kg_m3() > Material::Concrete.density_kg_m3());
        assert!(Material::Steel.break_energy_j_kg() > Material::Wood.break_energy_j_kg());
        assert!(Material::Wood.break_energy_j_kg() > Material::Glass.break_energy_j_kg());
        assert!(Material::Wood.burns() && Material::Plant.burns());
        assert!(!Material::Concrete.burns() && !Material::Steel.burns());
        assert!(Material::Steel.heat_weakens() > Material::Concrete.heat_weakens());
        assert_eq!(Material::Glass.failure(), Failure::Shatters);
        for material in Material::ALL {
            assert!(material.density_kg_m3() > 0.0 && material.break_energy_j_kg() > 0.0);
            assert!((0.0..=1.0).contains(&material.fuel()));
            assert!((0.0..=1.0).contains(&material.heat_weakens()));
            assert!(!material.words().is_empty());
        }
    }
}
