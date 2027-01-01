//! What the games of a pier stand in: stalls and machines, for the models of landmarks, and
//! what moves in them.
//!
//! A game is seen from where it is played (`ow_games::PierGame`): -Z leads away from the
//! player. The front of a stand is therefore on its +Z side here.

use ow_agents::Festival;
use ow_assembly::{Piece, PieceShape};
use ow_games::{PierGameKind, PierLook};
use ow_math::{Quat, Vec3};
use ow_props::Prop;
use ow_session::PrimitiveShape;
use std::f32::consts::{FRAC_PI_2, PI};

/// The colour of the front of a counter for prizes, as linear red, green, blue and alpha.
const WOOD: [f32; 4] = [0.36, 0.2, 0.09, 1.0];
const WHITE: [f32; 4] = [0.86, 0.83, 0.76, 1.0];
const GOLD: [f32; 4] = [0.8, 0.5, 0.08, 1.0];
/// How strongly the bulbs of a stand shine by day and by night, as linear red, green and blue
/// in candela per square metre.
const BULBS_CD_M2: [f32; 3] = [1_300.0, 900.0, 430.0];
/// How large the screen of a machine is, in metres.
pub(crate) const SCREEN_M: [f32; 2] = [0.56, 0.392];

/// What somebody can do at a stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameStand {
    /// Play a game.
    Game(PierGameKind),
    /// Change tickets for prizes.
    Prizes,
    /// Guess what a festival asks, for a prize.
    Guess(Festival),
}

/// Where a game is played, or prizes are given, on a landmark.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GameSpot {
    /// What it is.
    pub stand: GameStand,
    /// The floor under the middle of its front edge, by the landmark's own axes, in metres.
    pub at: Vec3,
    /// How far it is turned about Y, in radians: 0 has whoever plays look towards -Z.
    pub turned_rad: f32,
}

impl GameSpot {
    /// A place by the landmark's own axes, given where it is as the game is seen, in metres.
    pub fn place(&self, seen: Vec3) -> Vec3 {
        self.at + self.rotation().rotate(seen)
    }

    /// How the game is turned on the landmark.
    pub fn rotation(&self) -> Quat {
        Quat::from_rotation_y(self.turned_rad)
    }

    /// The pieces the stand is made of, painted in a colour given as linear red, green, blue
    /// and alpha.
    pub fn pieces(&self, color: [f32; 4]) -> Vec<Piece> {
        let mut pieces = Vec::new();
        let faces_us = Quat::from_rotation_y(PI);
        // A model stands on the floor, its middle so far from the front edge.
        let mut stand = |prop: Prop, z: f32, color: [f32; 4]| {
            pieces.push(Piece::prop(prop, Vec3::Z * z, faces_us, color));
        };
        match self.stand {
            GameStand::Game(kind) => match kind {
                PierGameKind::Bottles => {
                    stand(Prop::FairStall, -1.38, color);
                    stand(Prop::BottleShelf, -2.835, color);
                }
                PierGameKind::Rings => {
                    stand(Prop::FairStall, -1.38, color);
                    stand(Prop::BottleTable, -1.85, color);
                }
                PierGameKind::Balloons => {
                    stand(Prop::FairStall, -1.38, color);
                    stand(Prop::DartBoard, -2.93, color);
                }
                PierGameKind::Roller => stand(Prop::BallLane, -1.52, color),
                PierGameKind::Claw => stand(Prop::ClawCase, -0.42, color),
                PierGameKind::Gophers => stand(Prop::GopherGarden, -0.52, color),
                PierGameKind::Bricks | PierGameKind::Worm => {
                    stand(Prop::GameCabinet, -0.37, color);
                }
            },
            // What is guessed from is put out by whoever minds it.
            GameStand::Guess(_) => stand(Prop::FairStall, -1.38, color),
            GameStand::Prizes => {
                let mut block = |middle: [f32; 3], size: [f32; 3], color: [f32; 4]| {
                    let (middle, size) = (Vec3::from_array(middle), Vec3::from_array(size));
                    pieces.push(Piece::block(middle, size, color));
                };
                block([0.0, 0.47, -0.3], [3.2, 0.94, 0.6], color);
                block([0.0, 0.97, -0.3], [3.3, 0.06, 0.7], WOOD);
                block([0.0, 1.35, -2.35], [3.3, 2.7, 0.08], color);
                for shelf in [0.55, 1.2, 1.85] {
                    block([0.0, shelf, -2.05], [3.2, 0.04, 0.55], WOOD);
                }
                // The prizes, the largest at the top.
                let toys = [
                    (Prop::PlushDolphin, [0.12, 0.32, 0.6, 1.0]),
                    (Prop::PlushOctopus, [0.55, 0.16, 0.5, 1.0]),
                    (Prop::TeddyBear, [0.55, 0.28, 0.1, 1.0]),
                    (Prop::ToyRobot, [0.6, 0.08, 0.05, 1.0]),
                    (Prop::BeachBall, [0.8, 0.1, 0.08, 1.0]),
                ];
                for (shelf, (up, high_m, count)) in
                    [(0.57, 0.3, 7), (1.22, 0.42, 5), (1.87, 0.62, 4)]
                        .into_iter()
                        .enumerate()
                {
                    for place in 0..count {
                        let (prop, tone) = toys[(place + shelf * 2) % toys.len()];
                        let x = (place as f32 + 0.5) / count as f32 * 3.0 - 1.5;
                        let mut toy = Piece::prop(prop, Vec3::new(x, up, -2.05), faces_us, tone);
                        let times = high_m / toy.size.y.max(toy.size.x).max(toy.size.z);
                        toy.center.y = up + toy.size.y * times * 0.5;
                        toy.size *= times;
                        pieces.push(toy);
                    }
                }
            }
        }
        // What the stall is about stands on its roof, as large as a child.
        let sign = match self.stand {
            GameStand::Game(PierGameKind::Bottles) => Some((
                Prop::MilkBottle,
                Vec3::new(0.4, 0.9, 0.4),
                Quat::IDENTITY,
                GOLD,
            )),
            GameStand::Game(PierGameKind::Rings) => Some((
                Prop::RopeRing,
                Vec3::new(0.85, 0.12, 0.85),
                Quat::from_rotation_x(FRAC_PI_2),
                GOLD,
            )),
            GameStand::Game(PierGameKind::Balloons) => Some((
                Prop::ToyBalloon,
                Vec3::new(0.7, 0.82, 0.7),
                Quat::IDENTITY,
                color,
            )),
            _ => None,
        };
        if let Some((prop, size, rotation, color)) = sign {
            let mut piece = Piece::prop(prop, Vec3::ZERO, rotation, color);
            piece.center = Vec3::new(0.0, 2.75 + size.y.max(size.z) * 0.5, -0.6);
            piece.size = size;
            pieces.push(piece);
        }
        for piece in &mut pieces {
            if matches!(piece.shape, PieceShape::Prop(prop) if prop.has_lamp()) {
                piece.light = Some(BULBS_CD_M2);
            }
        }
        pieces
            .iter()
            .map(|piece| piece.carried(self.at, self.rotation()))
            .collect()
    }

    /// Where the middle of the stand's screen is and how it is turned, by the landmark's own
    /// axes, if it has one.
    pub(crate) fn screen(&self) -> Option<(Vec3, Quat)> {
        let GameStand::Game(kind) = self.stand else {
            return None;
        };
        let (at, leans_rad) = match kind {
            PierGameKind::Roller => (Vec3::new(0.0, 2.12, -2.175), 0.0),
            PierGameKind::Gophers => (Vec3::new(0.0, 1.55, -0.955), 0.0),
            // The upper edge of the screen of a cabinet leans away.
            PierGameKind::Bricks | PierGameKind::Worm => (Vec3::new(0.0, 1.302, -0.38), -0.2),
            _ => return None,
        };
        let turned = self.rotation() * Quat::from_rotation_x(leans_rad);
        Some((self.place(at), turned))
    }
}

/// How something that moves in a game is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PartLook {
    /// What it is.
    pub(crate) shape: PrimitiveShape,
    /// Its size and its colour.
    pub(crate) size: Vec3,
    pub(crate) color: [f32; 4],
    /// From the place the game gives to the middle of the model, by the model's own axes, in
    /// metres.
    pub(crate) to_middle: Vec3,
    /// How it is turned beside how the game has it.
    pub(crate) turned: Quat,
}

/// How a part looks.
pub(crate) fn look_of(look: PierLook) -> PartLook {
    /// The colours balloons come in.
    const BALLOONS: [[f32; 4]; 6] = [
        [0.75, 0.03, 0.03, 1.0],
        [0.9, 0.6, 0.03, 1.0],
        [0.04, 0.22, 0.75, 1.0],
        [0.05, 0.5, 0.12, 1.0],
        [0.85, 0.2, 0.5, 1.0],
        [0.4, 0.08, 0.55, 1.0],
    ];
    /// The toys in the case of the claw.
    const TOYS: [(Prop, [f32; 4]); 5] = [
        (Prop::PlushDolphin, [0.12, 0.32, 0.6, 1.0]),
        (Prop::PlushOctopus, [0.55, 0.16, 0.5, 1.0]),
        (Prop::TeddyBear, [0.55, 0.28, 0.1, 1.0]),
        (Prop::ToyRobot, [0.6, 0.08, 0.05, 1.0]),
        (Prop::BeachBall, [0.8, 0.1, 0.08, 1.0]),
    ];
    /// How long the longest side of a toy in the case is, in metres.
    const TOY_M: f32 = 0.19;
    // One whose place is that of its middle.
    let of = |prop: Prop, color: [f32; 4], times: f32| {
        let it = prop.measure();
        PartLook {
            shape: PrimitiveShape::Prop(prop),
            size: (it.high - it.low) * times,
            color,
            to_middle: Vec3::ZERO,
            turned: Quat::IDENTITY,
        }
    };
    // One whose place is that of the zero of its model.
    let standing = |prop: Prop, color: [f32; 4], times: f32, turned: Quat| {
        let it = prop.measure();
        PartLook {
            to_middle: (it.low + it.high) * (0.5 * times),
            turned,
            ..of(prop, color, times)
        }
    };
    let ball = |across_m: f32, color: [f32; 4]| PartLook {
        shape: PrimitiveShape::Sphere,
        size: Vec3::splat(across_m),
        color,
        to_middle: Vec3::ZERO,
        turned: Quat::IDENTITY,
    };
    let faces_us = Quat::from_rotation_y(PI);
    match look {
        PierLook::Bottle => of(Prop::MilkBottle, [0.7, 0.05, 0.04, 1.0], 1.0),
        PierLook::Ring => of(Prop::RopeRing, [0.7, 0.08, 0.04, 1.0], 1.0),
        PierLook::Balloon(color) => {
            let color = BALLOONS[usize::from(color) % BALLOONS.len()];
            of(Prop::ToyBalloon, color, 0.92)
        }
        PierLook::Dart => of(Prop::Dart, [0.8, 0.08, 0.05, 1.0], 1.0),
        PierLook::Ball => ball(0.074, WHITE),
        PierLook::WoodBall => ball(0.088, [0.5, 0.26, 0.1, 1.0]),
        PierLook::Gopher => standing(Prop::Gopher, [0.32, 0.17, 0.07, 1.0], 1.0, faces_us),
        PierLook::Mallet => {
            let it = Prop::SoftMallet.measure();
            // Its head is at the far end.
            let head = Vec3::new(0.0, 0.05, it.low.z + 0.05);
            PartLook {
                to_middle: (it.low + it.high) * 0.5 - head,
                ..of(Prop::SoftMallet, [0.75, 0.06, 0.05, 1.0], 1.0)
            }
        }
        PierLook::Claw => standing(Prop::CraneClaw, [0.8, 0.5, 0.05, 1.0], 1.0, Quat::IDENTITY),
        PierLook::Toy(toy) => {
            let (prop, color) = TOYS[usize::from(toy) % TOYS.len()];
            let it = prop.measure();
            let long_m = (it.high - it.low)
                .to_array()
                .into_iter()
                .fold(0.0, f32::max);
            standing(prop, color, TOY_M / long_m.max(1e-6), faces_us)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_games::{CLAW_FLOOR_M, GOPHER_TOP_M, NECKS, neck_at, pier_balloon_at};

    fn spot(kind: PierGameKind) -> GameSpot {
        GameSpot {
            stand: GameStand::Game(kind),
            at: Vec3::ZERO,
            turned_rad: 0.0,
        }
    }

    /// The faces of a stand, each as its three corners.
    fn faces(kind: PierGameKind) -> Vec<[Vec3; 3]> {
        let mesh = crate::pieces::pieces_mesh(&spot(kind).pieces([0.6, 0.05, 0.05, 1.0]));
        let (indices, _) = mesh.indices.as_chunks::<3>();
        indices
            .iter()
            .map(|corners| corners.map(|at| Vec3::from_array(mesh.positions[at as usize])))
            .collect()
    }

    /// How high the highest face over or under a place is, in metres, below `under_m`.
    fn top_m(faces: &[[Vec3; 3]], x: f32, z: f32, under_m: f32) -> f32 {
        let side = |a: Vec3, b: Vec3| (b.x - a.x) * (z - a.z) - (b.z - a.z) * (x - a.x);
        faces
            .iter()
            .filter(|[a, b, c]| {
                let sides = [side(*a, *b), side(*b, *c), side(*c, *a)];
                sides.iter().all(|one| *one >= 0.0) || sides.iter().all(|one| *one <= 0.0)
            })
            .map(|corners| corners.iter().map(|at| at.y).fold(f32::MIN, f32::max))
            .filter(|top| *top < under_m)
            .fold(0.0, f32::max)
    }

    #[test]
    fn the_stands_are_where_the_games_take_them_to_be() {
        let rings = faces(PierGameKind::Rings);
        for (across, row) in [(0, 0), (3, 2), (NECKS.0 - 1, NECKS.1 - 1)] {
            let neck = neck_at(across, row).as_vec3();
            let is = top_m(&rings, neck.x + 0.004, neck.z + 0.003, 1.5);
            assert!((is - neck.y).abs() < 0.01, "{is} for {neck:?}");
        }
        let claw = faces(PierGameKind::Claw);
        let floor = top_m(&claw, 0.13, -0.51, 1.2);
        assert!((floor - CLAW_FLOOR_M as f32).abs() < 0.005, "{floor}");
        let lawn = top_m(&faces(PierGameKind::Gophers), 0.12, -0.58, 1.0);
        assert!((lawn - GOPHER_TOP_M as f32).abs() < 0.005, "{lawn}");
        let shelf = top_m(&faces(PierGameKind::Bottles), 0.33, -2.71, 1.2);
        let stands = ow_games::BOTTLES_AT_M.0 as f32;
        assert!((shelf - stands).abs() < 0.005, "{shelf}");
        let lane = top_m(&faces(PierGameKind::Roller), 0.21, -0.53, 1.2);
        assert!((lane - 0.8).abs() < 0.005, "{lane}");
        // The balloons hang before the board.
        let board = faces(PierGameKind::Balloons);
        let balloon = pier_balloon_at(0).as_vec3();
        let nearest = board
            .iter()
            .flatten()
            .filter(|at| at.y < 2.36 && at.y > 0.9 && at.x.abs() < 1.05 && at.z < -2.8)
            .map(|at| at.z)
            .fold(f32::MIN, f32::max);
        assert!(balloon.z - 0.12 > nearest - 0.05, "{} {nearest}", balloon.z);
    }

    #[test]
    fn a_screen_is_before_its_machine_and_not_within_it() {
        for kind in [
            PierGameKind::Roller,
            PierGameKind::Gophers,
            PierGameKind::Bricks,
        ] {
            let (at, turned) = spot(kind).screen().unwrap();
            let out = turned.rotate(Vec3::Z);
            let (right, up) = (turned.rotate(Vec3::X), turned.rotate(Vec3::Y));
            let [wide, high] = SCREEN_M.map(|side| side * 0.5);
            for [a, b, c] in faces(kind) {
                let normal = (b - a).cross(c - a).normalize_or(Vec3::Y);
                // What lies along the screen lies behind all of it.
                if normal.dot(out) < 0.99 {
                    continue;
                }
                let sides = [a, b, c].map(|corner| corner - at);
                let is_over = sides
                    .iter()
                    .any(|to| to.dot(right).abs() < wide * 0.99 && to.dot(up).abs() < high * 0.99);
                if is_over {
                    assert!(sides[0].dot(out) < -0.001, "{kind:?}");
                }
            }
            // And some of the machine is right behind it.
            let behind = faces(kind).into_iter().any(|[a, b, c]| {
                let normal = (b - a).cross(c - a).normalize_or(Vec3::Y);
                let back_m = -(a - at).dot(out);
                normal.dot(out) > 0.99 && (0.001..0.03).contains(&back_m)
            });
            assert!(behind, "{kind:?}");
        }
    }

    #[test]
    fn every_part_has_a_look_of_its_size() {
        for look in [
            PierLook::Bottle,
            PierLook::Ring,
            PierLook::Balloon(9),
            PierLook::Dart,
            PierLook::Ball,
            PierLook::WoodBall,
            PierLook::Gopher,
            PierLook::Mallet,
            PierLook::Claw,
            PierLook::Toy(3),
        ] {
            let part = look_of(look);
            assert!(part.size.y > 0.01 && part.size.y < 0.9, "{look:?}");
            assert!(part.to_middle.length() < 0.5, "{look:?}");
        }
        let claw = look_of(PierLook::Claw);
        assert!(
            (claw.to_middle.y - 0.4).abs() < 0.01,
            "its tips are at zero"
        );
    }
}
