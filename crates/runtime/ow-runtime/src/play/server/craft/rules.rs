//! The rules for everything in `craft`, and what of them is left to a vehicle that has lost
//! parts.

use crate::play::lead::PADDLED_SHARE;
use ow_character::GrappleRules;
use ow_flight::{
    Aeroplanes, CanopyRules, FlapRules, FlightControls, FloatRules, FreefallRules,
    HeavyHelicopterRules, HelicopterControls, HelicopterMake, HelicopterRules, JetRules,
    JetpackRules, PlaneMake, PlaneRules, Rigging, SteadyRules, Wing, WingsuitRules,
};
use ow_nature::NatureRules;
use ow_rules::{RuleError, RuleSet};
use ow_vehicles::{
    BicycleRules, BikeRules, BoatRules, Build, DinghyRules, DirtBikeRules, DockRules, Handling,
    HorseRules, JetSkiRules, KayakRules, MachineRules, PaddleboardRules, PartRules, Parts,
    ScooterRules, SkateRules, SkateboardRules, StuntRules, SubRules, WindsurferRules,
};
use ow_weather::Weather;

/// How many times as fast as its pedals turn it a helicopter spins without its tail rotor.
const SPINS_TIMES: f64 = 2.4;

/// The rules for everything in this module.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct GearRules {
    pub(crate) freefall: FreefallRules,
    pub(crate) wingsuit: WingsuitRules,
    pub(crate) canopy: CanopyRules,
    pub(crate) jetpack: JetpackRules,
    pub(crate) grapple: GrappleRules,
    pub(crate) plane: PlaneRules,
    pub(crate) floats: FloatRules,
    pub(crate) jet: JetRules,
    pub(crate) flaps: FlapRules,
    pub(crate) steady: SteadyRules,
    pub(crate) helicopter: HelicopterRules,
    pub(crate) heavy_helicopter: HeavyHelicopterRules,
    pub(crate) boat: BoatRules,
    pub(crate) dinghy: DinghyRules,
    pub(crate) jet_ski: JetSkiRules,
    pub(crate) paddleboard: PaddleboardRules,
    pub(crate) windsurfer: WindsurferRules,
    pub(crate) kayak: KayakRules,
    pub(crate) bike: BikeRules,
    pub(crate) dirt_bike: DirtBikeRules,
    pub(crate) stunts: StuntRules,
    pub(crate) bicycle: BicycleRules,
    pub(crate) scooter: ScooterRules,
    pub(crate) dock: DockRules,
    pub(crate) skateboard: SkateboardRules,
    pub(crate) skates: SkateRules,
    pub(crate) machine: MachineRules,
    pub(crate) horse: HorseRules,
    pub(crate) sub: SubRules,
    pub(crate) parts: PartRules,
    /// What the world is like that all of it is used in.
    pub(crate) nature: NatureRules,
    /// What a vehicle that has lost parts can still do of what the rules say, where that is
    /// not in the rules themselves.
    pub(crate) left: Handling,
}

impl GearRules {
    /// The realistic or the arcade presets.
    pub(crate) fn preset(arcade: bool) -> Self {
        if arcade {
            Self {
                freefall: FreefallRules::arcade(),
                wingsuit: WingsuitRules::arcade(),
                canopy: CanopyRules::arcade(),
                jetpack: JetpackRules::arcade(),
                grapple: GrappleRules::arcade(),
                plane: PlaneRules::arcade(),
                floats: FloatRules::default(),
                jet: JetRules::arcade(),
                flaps: FlapRules::default(),
                steady: SteadyRules::default(),
                helicopter: HelicopterRules::arcade(),
                heavy_helicopter: HeavyHelicopterRules::arcade(),
                boat: BoatRules::arcade(),
                dinghy: DinghyRules::arcade(),
                jet_ski: JetSkiRules::arcade(),
                paddleboard: PaddleboardRules::arcade(),
                windsurfer: WindsurferRules::arcade(),
                kayak: KayakRules::arcade(),
                bike: BikeRules::arcade(),
                dirt_bike: DirtBikeRules::arcade(),
                stunts: StuntRules::default(),
                bicycle: BicycleRules::default(),
                scooter: ScooterRules::default(),
                dock: DockRules::default(),
                skateboard: SkateboardRules::default(),
                skates: SkateRules::default(),
                machine: MachineRules::default(),
                horse: HorseRules::default(),
                sub: SubRules::arcade(),
                parts: PartRules::default(),
                nature: NatureRules::default(),
                left: Handling::default(),
            }
        } else {
            Self {
                freefall: FreefallRules::realistic(),
                wingsuit: WingsuitRules::realistic(),
                canopy: CanopyRules::realistic(),
                jetpack: JetpackRules::realistic(),
                grapple: GrappleRules::realistic(),
                plane: PlaneRules::realistic(),
                floats: FloatRules::default(),
                jet: JetRules::realistic(),
                flaps: FlapRules::default(),
                steady: SteadyRules::default(),
                helicopter: HelicopterRules::realistic(),
                heavy_helicopter: HeavyHelicopterRules::realistic(),
                boat: BoatRules::realistic(),
                dinghy: DinghyRules::realistic(),
                jet_ski: JetSkiRules::realistic(),
                paddleboard: PaddleboardRules::realistic(),
                windsurfer: WindsurferRules::realistic(),
                kayak: KayakRules::realistic(),
                bike: BikeRules::realistic(),
                dirt_bike: DirtBikeRules::realistic(),
                stunts: StuntRules::default(),
                bicycle: BicycleRules::default(),
                scooter: ScooterRules::default(),
                dock: DockRules::default(),
                skateboard: SkateboardRules::default(),
                skates: SkateRules::default(),
                machine: MachineRules::default(),
                horse: HorseRules::default(),
                sub: SubRules::realistic(),
                parts: PartRules::default(),
                nature: NatureRules::default(),
                left: Handling::default(),
            }
        }
    }

    /// What these come to in the world they are used in, for what does not reckon with it
    /// each step: lines swing by its gravity, propellers and sails push on its air.
    #[must_use]
    pub(crate) fn in_world(&self) -> Self {
        let mut here = *self;
        let nature = &self.nature;
        here.grapple = here.grapple.in_world(nature);
        // An engine gives no more than it is built for, however thick the air.
        let breathes = nature.air_share().min(1.0);
        here.plane.thrust_n *= breathes;
        here.plane.power_w *= breathes;
        here.jet.thrust_n *= breathes;
        here.jet.power_w *= breathes;
        here.dinghy.sail_m2 *= nature.air_share();
        here.windsurfer.sail_m2 *= nature.air_share();
        here
    }

    /// How the ground holds tyres and hooves in this weather and this world, 0 to 1.
    pub(crate) fn grip_in(&self, weather: &Weather) -> f64 {
        weather.grip() * self.nature.grip
    }

    /// The rules of every aeroplane.
    fn aeroplanes(&self) -> Aeroplanes {
        Aeroplanes {
            light: self.plane,
            floats: self.floats,
            jet: self.jet,
            flaps: self.flaps,
        }
    }

    /// The rules of an aeroplane of this make.
    pub(crate) fn plane_of(&self, make: PlaneMake) -> PlaneRules {
        self.aeroplanes().of(make)
    }

    /// How high the balance point of one that is rigged so is over what it stands on, in metres.
    pub(crate) fn stands_m(&self, make: PlaneMake, rigging: &Rigging) -> f64 {
        self.aeroplanes().stands_m(make, rigging)
    }

    /// Lets the flaps, the wheels and the engines of an aeroplane move on for `dt` seconds.
    pub(crate) fn rig(
        &self,
        rigging: &mut Rigging,
        make: PlaneMake,
        (airspeed_m_s, throttle): (f64, f64),
        dt: f64,
    ) {
        rigging.step(dt, make, (&self.flaps, &self.jet), airspeed_m_s, throttle);
    }

    /// Its wing as it is rigged, in the water or out of it.
    pub(crate) fn wing_of(&self, make: PlaneMake, rigging: &Rigging, in_water: bool) -> Wing {
        self.aeroplanes().wing(make, rigging, in_water)
    }

    /// The rules of a helicopter of this make.
    pub(crate) fn helicopter_of(&self, make: HelicopterMake) -> HelicopterRules {
        match make {
            HelicopterMake::Light => self.helicopter,
            HelicopterMake::Heavy => self.heavy_helicopter.moving(),
        }
    }

    /// The rules of a vehicle whose parts are like this.
    #[must_use]
    pub(crate) fn worn(&self, build: Build, parts: Parts) -> Self {
        let mut worn = *self;
        if parts == Parts::WHOLE {
            return worn;
        }
        let left = parts.handling(build);
        worn.left = left;
        match build {
            // Each wheel of a car is reckoned with by itself.
            Build::Car => {}
            Build::Motorcycle => {
                let leans = |most_rad: f64| (most_rad.clamp(0.0, 1.4).tan() * left.grip).atan();
                let bike = &mut worn.bike;
                bike.power_w *= left.power;
                bike.drive_n *= left.power;
                bike.braking_m_s2 *= left.grip;
                bike.max_lean_rad = leans(bike.max_lean_rad);
                bike.rolling_drag += left.scrapes;
                let bike = &mut worn.dirt_bike;
                bike.power_w *= left.power;
                bike.drive_n *= left.power;
                bike.braking_m_s2 *= left.grip;
                bike.max_lean_rad = leans(bike.max_lean_rad);
                bike.rolling_drag += left.scrapes;
            }
            Build::Boat => {
                // Without its motor it is paddled.
                worn.boat.thrust_n *= left.power.max(PADDLED_SHARE.into());
                worn.boat.turn_rate_rad_s *= left.steering;
                worn.boat.hull_drag_n_s2_per_m2 *= left.drag;
            }
            Build::Aeroplane | Build::Seaplane => {
                let plane = &mut worn.plane;
                plane.wing_area_m2 *= left.lift;
                plane.thrust_n *= left.power;
                plane.power_w *= left.power;
                plane.pitch_rate_rad_s *= left.steering;
                plane.drag_at_zero_lift *= left.drag;
            }
            Build::Jet => {
                let jet = &mut worn.jet;
                jet.wing_area_m2 *= left.lift;
                jet.thrust_n *= left.power;
                jet.power_w *= left.power;
                jet.pitch_rate_rad_s *= left.steering;
                jet.drag_at_zero_lift *= left.drag;
            }
            Build::HeavyHelicopter => {
                let helicopter = &mut worn.heavy_helicopter;
                helicopter.power_w *= left.power;
                helicopter.turn_rate_rad_s *= left.steering.max(left.rolls * SPINS_TIMES);
            }
            Build::Helicopter => {
                let helicopter = &mut worn.helicopter;
                helicopter.power_w *= left.power;
                // It spins faster than its pedals ever turned it.
                helicopter.turn_rate_rad_s *= left.steering.max(left.rolls * SPINS_TIMES);
            }
        }
        worn
    }

    /// What is left of a wing and of its pilot's hold on it when the aeroplane has lost
    /// parts: it slides, falls to one side and scrapes along the ground.
    pub(crate) fn wear_wing(&self, wing: &mut Wing, controls: &mut FlightControls, grounded: bool) {
        wing.side_force *= self.left.tracks;
        wing.rolling_drag += self.left.scrapes;
        if !grounded {
            controls.roll = (controls.roll + self.left.rolls).clamp(-1.0, 1.0);
        }
    }

    /// The same for a helicopter: without its tail rotor it turns round and round in the air.
    pub(crate) fn wear_rotors(&self, controls: &mut HelicopterControls, grounded: bool) {
        if !grounded {
            let keeps = 1.0 - self.left.rolls;
            controls.turn = (controls.turn * keeps + self.left.rolls).clamp(-1.0, 1.0);
        }
    }

    /// Lays a rule set over the presets.
    pub(crate) fn apply(&mut self, rules: &RuleSet) -> Result<(), RuleError> {
        self.freefall.apply(rules)?;
        self.wingsuit.apply(rules)?;
        self.canopy.apply(rules)?;
        self.jetpack.apply(rules)?;
        self.grapple.apply(rules)?;
        self.plane.apply(rules)?;
        self.floats.apply(rules)?;
        self.jet.apply(rules)?;
        self.flaps.apply(rules)?;
        self.steady.apply(rules)?;
        self.helicopter.apply(rules)?;
        self.heavy_helicopter.apply(rules)?;
        self.boat.apply(rules)?;
        self.dinghy.apply(rules)?;
        self.jet_ski.apply(rules)?;
        self.paddleboard.apply(rules)?;
        self.windsurfer.apply(rules)?;
        self.kayak.apply(rules)?;
        self.dirt_bike.apply(rules)?;
        self.sub.apply(rules)?;
        self.parts.apply(rules)?;
        self.nature.apply(rules)?;
        self.stunts.apply(rules)?;
        self.bicycle.apply(rules)?;
        self.scooter.apply(rules)?;
        self.dock.apply(rules)?;
        self.skateboard.apply(rules)?;
        self.skates.apply(rules)?;
        self.machine.apply(rules)?;
        self.horse.apply(rules)?;
        self.bike.apply(rules)
    }

    /// Every value as a rule set.
    pub(crate) fn rule_set(&self) -> RuleSet {
        let mut rules = self.freefall.rule_set();
        for part in [
            self.wingsuit.rule_set(),
            self.canopy.rule_set(),
            self.jetpack.rule_set(),
            self.grapple.rule_set(),
            self.stunts.rule_set(),
            self.plane.rule_set(),
            self.floats.rule_set(),
            self.jet.rule_set(),
            self.flaps.rule_set(),
            self.steady.rule_set(),
            self.helicopter.rule_set(),
            self.heavy_helicopter.rule_set(),
            self.boat.rule_set(),
            self.dinghy.rule_set(),
            self.jet_ski.rule_set(),
            self.paddleboard.rule_set(),
            self.windsurfer.rule_set(),
            self.kayak.rule_set(),
            self.dirt_bike.rule_set(),
            self.bike.rule_set(),
            self.bicycle.rule_set(),
            self.scooter.rule_set(),
            self.dock.rule_set(),
            self.skateboard.rule_set(),
            self.skates.rule_set(),
            self.machine.rule_set(),
            self.sub.rule_set(),
            self.parts.rule_set(),
            self.nature.rule_set(),
        ] {
            rules.overlay(&part);
        }
        rules
    }
}
