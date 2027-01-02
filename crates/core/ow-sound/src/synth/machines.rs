//! Engines, wheels and what else people have made.

use crate::tape::{Tape, scattered, wander};
use ow_math::SeededRng;
use std::f32::consts::TAU;

/// What an engine is like.
struct Engine {
    /// Turns a minute.
    rpm: f32,
    /// How often it fires each turn.
    fires: f32,
    /// How much one firing differs from the next, 0 to 1.
    uneven: f32,
    /// The pipes it sounds through: the pitch, how quickly it dies in
    /// seconds and how loud it is.
    pipes: &'static [(f32, f32, f32)],
    /// How loud its valves and gears are, and about what pitch.
    rattle: (f32, f32),
    /// How loud the firing itself is under it all.
    hum: f32,
    /// How loud its breath is.
    breath: f32,
}

/// Two seconds or so of an engine: a blow down its pipes each time it fires,
/// no two quite alike, with a whole number of turns so that it goes round.
fn engine(like: &Engine, seed: u64) -> Tape {
    let every_s = 60.0 / (like.rpm * like.fires);
    // A whole number of two turns, after which the same cylinder fires.
    let round = (like.fires * 2.0) as usize;
    let firings = ((2.2 / every_s) as usize / round).max(1) * round;
    let seconds = firings as f32 * every_s;
    let mut rng = SeededRng::new(seed);
    let cylinder: Vec<f32> = (0..round)
        .map(|_| 1.0 - like.uneven * rng.next_f64() as f32)
        .collect();
    let mut out = Tape::blank(seconds);
    let blow = Tape::ring(0.09, like.pipes).with(
        &Tape::noise(0.09, seed + 1)
            .band(700.0, 0.5)
            .struck(0.001, 0.004),
        0.5,
    );
    let tick = Tape::noise(0.01, seed + 2)
        .band(like.rattle.1, 1.5)
        .struck(0.0005, 0.0012);
    for firing in 0..firings {
        let at = firing as f32 * every_s;
        let loud = cylinder[firing % round] * (0.92 + 0.16 * rng.next_f64() as f32);
        out = out.round(&blow, at, loud);
        out = out.round(&tick, at + every_s * 0.35, like.rattle.0 * loud);
        out = out.round(&tick, at + every_s * 0.8, like.rattle.0 * 0.6);
    }
    // The hum under it: the firing itself and its overtones.
    let fires_hz = 1.0 / every_s;
    let hum = Tape::of(seconds, |t| {
        let turn = TAU * fires_hz * t;
        turn.sin() + 0.55 * (2.0 * turn + 0.6).sin() + 0.3 * (3.0 * turn + 1.7).sin()
    });
    let breath = Tape::noise(seconds + 0.2, seed + 3)
        .band(900.0, 0.4)
        .seamless(0.2);
    out.with(&hum, like.hum).with(&breath, like.breath)
}

pub(super) fn car(rpm: f32) -> Tape {
    engine(
        &Engine {
            rpm,
            fires: 2.0,
            uneven: 0.25,
            pipes: &[
                (105.0, 0.012, 0.5),
                (230.0, 0.01, 1.0),
                (480.0, 0.007, 0.8),
                (1_050.0, 0.003, 0.35),
            ],
            rattle: (0.35, 3_200.0),
            hum: 0.22,
            breath: 0.35,
        },
        101,
    )
    .driven(0.6)
}

pub(super) fn diesel(rpm: f32) -> Tape {
    engine(
        &Engine {
            rpm,
            fires: 3.0,
            uneven: 0.35,
            pipes: &[
                (80.0, 0.02, 0.6),
                (170.0, 0.014, 1.0),
                (420.0, 0.008, 1.0),
                (1_250.0, 0.003, 0.8),
            ],
            rattle: (1.1, 1_900.0),
            hum: 0.35,
            breath: 0.3,
        },
        111,
    )
    .driven(0.6)
}

pub(super) fn motorcycle(rpm: f32) -> Tape {
    engine(
        &Engine {
            rpm,
            fires: 1.0,
            uneven: 0.4,
            pipes: &[
                (125.0, 0.014, 0.8),
                (290.0, 0.01, 1.0),
                (640.0, 0.005, 0.7),
                (1_600.0, 0.003, 0.4),
            ],
            rattle: (0.4, 3_600.0),
            hum: 0.35,
            breath: 0.35,
        },
        121,
    )
    .driven(0.8)
}

pub(super) fn outboard(rpm: f32) -> Tape {
    let motor = engine(
        &Engine {
            rpm,
            fires: 3.0,
            uneven: 0.2,
            pipes: &[
                (210.0, 0.006, 1.0),
                (520.0, 0.004, 1.0),
                (1_300.0, 0.002, 0.7),
            ],
            rattle: (0.4, 2_600.0),
            hum: 0.55,
            breath: 0.2,
        },
        131,
    )
    .driven(0.8);
    // The water it stirs.
    let seconds = motor.seconds();
    let water = Tape::noise(seconds + 0.3, 132)
        .band(520.0, 0.5)
        .seamless(0.3);
    motor.with(&water, 0.9)
}

pub(super) fn propeller(rpm: f32) -> Tape {
    // Two blades pass twice a turn, as often as four cylinders fire.
    let passes_hz = rpm / 60.0 * 2.0;
    let whole = (2.4 * passes_hz).round();
    let seconds = whole / passes_hz;
    let blades = Tape::of(seconds, |t| {
        (1..=14)
            .map(|over| {
                let over = over as f32;
                (TAU * passes_hz * over * t + over * over * 0.4).sin() / over.powf(0.75)
            })
            .sum()
    });
    // The air each blade cuts.
    let air = Tape::noise(seconds + 0.3, 141)
        .band(1_100.0, 0.5)
        .seamless(0.3)
        .shaped(|t| 0.4 + 0.6 * (TAU * passes_hz * t).sin().max(0.0));
    blades.with(&air, 1.6).driven(0.5)
}

pub(super) fn rotor(rpm: f32) -> Tape {
    // Each of two blades slaps the air as it goes by, a dull thud with a
    // rush of air behind it, over the drone of the engine and the whine of
    // the small rotor at the tail, which turns six times as fast.
    let passes_hz = rpm / 60.0 * 2.0;
    let whole = (2.4 * passes_hz).round();
    let seconds = whole / passes_hz;
    let slap = |t: f32| {
        let after = (t * passes_hz).fract();
        (-after * 9.0).exp() * (1.0 - (-after * 60.0).exp())
    };
    let beat = Tape::of(seconds, |t| {
        (1..=30)
            .map(|over| {
                let over = over as f32;
                (TAU * passes_hz * over * t + over * over * 0.4).sin() / over.powf(0.35)
            })
            .sum::<f32>()
    });
    let thud = Tape::noise(seconds + 0.3, 145)
        .low(210.0)
        .seamless(0.3)
        .shaped(slap);
    let rush = Tape::noise(seconds + 0.3, 146)
        .band(700.0, 0.6)
        .seamless(0.3)
        .shaped(|t| 0.25 + 0.75 * slap(t));
    // Whole numbers of turns in the loop keep its ends together.
    let fires_hz = passes_hz * 6.0;
    let engine = Tape::of(seconds, |t| {
        (1..=8)
            .map(|over| {
                let over = over as f32;
                (TAU * fires_hz * over * t + over * over * 0.7).sin() / over
            })
            .sum::<f32>()
    });
    beat.with(&thud, 0.9)
        .with(&rush, 2.0)
        .with(&engine, 0.3)
        .driven(0.4)
}

pub(super) fn heavy_rotor(rpm: f32) -> Tape {
    // Four broad blades go by, each with a thump felt more than heard, and two turbines howl
    // over them. All of it goes round a whole number of times.
    let passes_hz = rpm / 60.0 * 4.0;
    let whole = (2.4 * passes_hz).round();
    let seconds = whole / passes_hz;
    let thump = |t: f32| {
        let after = (t * passes_hz).fract();
        (-after * 5.0).exp() * (1.0 - (-after * 40.0).exp())
    };
    let beat = Tape::of(seconds, |t| {
        (1..=18)
            .map(|over| {
                let over = over as f32;
                (TAU * passes_hz * over * t + over * over * 0.5).sin() / over.powf(0.6)
            })
            .sum::<f32>()
    });
    let thud = Tape::noise(seconds + 0.3, 147)
        .low(150.0)
        .seamless(0.3)
        .shaped(thump);
    let rush = Tape::noise(seconds + 0.3, 148)
        .band(560.0, 0.6)
        .seamless(0.3)
        .shaped(|t| 0.35 + 0.65 * thump(t));
    let whole_hz = |hz: f32| (hz * seconds).round() / seconds;
    let (low, high) = (whole_hz(1_480.0), whole_hz(1_510.0));
    let turbines = Tape::of(seconds, |t| (TAU * low * t).sin() + (TAU * high * t).sin());
    beat.with(&thud, 1.3)
        .with(&rush, 5.0)
        .with(&turbines, 0.16)
        .driven(0.4)
}

pub(super) fn turbofan() -> Tape {
    // The fan sings in front, a little out of step with the other engine's, and the air
    // behind roars low and tears.
    let seconds = 4.0;
    let roar = Tape::noise(seconds + 0.5, 158)
        .low(900.0)
        .with(&Tape::noise(seconds + 0.5, 159).low(160.0), 2.0)
        .with(&Tape::noise(seconds + 0.5, 160).band(2_000.0, 0.7), 0.35)
        .seamless(0.5);
    let fans = Tape::of(seconds, |t| {
        [
            (880.0, 1.0),
            (884.5, 0.9),
            (1_760.0, 0.5),
            (1_769.0, 0.45),
            (2_640.0, 0.2),
        ]
        .iter()
        .map(|(hz, loud)| (TAU * hz * t).sin() * loud)
        .sum::<f32>()
    });
    roar.with(&fans, 0.07)
}

pub(super) fn jet() -> Tape {
    let seconds = 3.0;
    let roar = Tape::noise(seconds + 0.4, 151)
        .low(1_400.0)
        .with(&Tape::noise(seconds + 0.4, 152).band(2_600.0, 0.6), 0.6)
        .with(&Tape::noise(seconds + 0.4, 153).low(180.0), 1.8)
        .seamless(0.4);
    // The turbine over it, with a whole number of turns.
    let whine = Tape::of(seconds, |t| {
        (TAU * 3_100.0 * t).sin() + 0.5 * (TAU * 4_650.0 * t).sin()
    });
    roar.with(&whine, 0.06)
}

pub(super) fn hydraulics() -> Tape {
    // A gear pump whines, the oil hisses through its valves, and the arm groans as it goes.
    // Each part goes round a whole number of times.
    let seconds = 3.0;
    let pump = Tape::of(seconds, |t| {
        let bends = 1.4 * (TAU * t / seconds).sin();
        [(210.0, 1.0), (420.0, 0.55), (630.0, 0.4), (1_050.0, 0.15)]
            .iter()
            .enumerate()
            .map(|(over, (hz, loud))| (TAU * hz * t + bends * (over + 1) as f32).sin() * loud)
            .sum::<f32>()
    });
    let hiss = Tape::noise(seconds + 0.3, 164)
        .band(2_600.0, 0.7)
        .seamless(0.3);
    let groan = Tape::noise(seconds + 0.3, 165)
        .band(260.0, 4.0)
        .seamless(0.3)
        .shaped(|t| 0.6 + 0.4 * (TAU * t / 1.5).sin());
    pump.with(&hiss, 0.35).with(&groan, 1.2)
}

pub(super) fn sweeping() -> Tape {
    // The fan howls and draws the air in with a rush, and the bristles rasp round and round
    // on the road.
    let seconds = 3.0;
    let fan = Tape::of(seconds, |t| {
        [(330.0, 1.0), (660.0, 0.5), (990.0, 0.22)]
            .iter()
            .map(|(hz, loud)| (TAU * hz * t).sin() * loud)
            .sum::<f32>()
    });
    let rush = Tape::noise(seconds + 0.3, 166)
        .band(900.0, 0.6)
        .seamless(0.3);
    let bristles = Tape::noise(seconds + 0.3, 167)
        .band(3_200.0, 0.8)
        .seamless(0.3)
        .shaped(|t| 0.6 + 0.4 * (TAU * 2.0 * t).sin());
    rush.with(&bristles, 0.7).with(&fan, 0.12)
}

pub(super) fn airliner() -> Tape {
    // From far below the air behind the engines is heard, which rumbles and tears, and
    // hardly the engines themselves. It comes and goes with the air between.
    let seconds = 9.0;
    Tape::noise(seconds + 1.0, 155)
        .low(420.0)
        .with(&Tape::noise(seconds + 1.0, 156).low(130.0), 1.6)
        .with(&Tape::noise(seconds + 1.0, 157).band(900.0, 0.7), 0.25)
        .seamless(1.0)
        .shaped(|t| 1.0 + 0.3 * (TAU * t / 4.5).sin() + 0.2 * (TAU * t / 3.0 + 1.0).sin())
}

pub(super) fn electric_motor() -> Tape {
    // The low notes warn who walks by; the high one is the motor's own whine.
    let seconds = 3.0;
    let motor = Tape::of(seconds, |t| {
        [(260.0, 0.8), (390.0, 1.0), (522.0, 0.5), (1_560.0, 0.12)]
            .iter()
            .map(|(hz, loud)| (TAU * hz * t).sin() * loud)
            .sum::<f32>()
            * (0.9 + 0.1 * (TAU * 2.0 * t).sin())
    });
    let whirr = Tape::noise(seconds + 0.3, 163).low(700.0).seamless(0.3);
    motor.with(&whirr, 0.5)
}

pub(super) fn thrusters() -> Tape {
    let seconds = 3.0;
    let motor = Tape::of(seconds, |t| {
        [(120.0, 1.0), (240.0, 0.6), (360.0, 0.4), (720.0, 0.18)]
            .iter()
            .map(|(hz, loud)| (TAU * hz * t).sin() * loud)
            .sum::<f32>()
            * (0.85 + 0.15 * (TAU * 4.0 * t).sin())
    });
    let water = Tape::noise(seconds + 0.3, 161).low(260.0).seamless(0.3);
    motor.with(&water, 2.2)
}

pub(super) fn freewheel() -> Tape {
    // Pawls over the teeth of a hub: 36 a turn, at two turns and a bit.
    let seconds = 2.0;
    let click = Tape::ring(0.012, &[(2_900.0, 0.0016, 1.0), (4_700.0, 0.001, 0.8)]);
    let mut out = Tape::blank(seconds);
    let mut rng = SeededRng::new(171);
    let clicks = 170;
    for at in 0..clicks {
        let loud = 0.7 + 0.5 * rng.next_f64() as f32;
        out = out.round(&click, at as f32 * seconds / clicks as f32, loud);
    }
    out.with(
        &Tape::noise(seconds + 0.2, 172)
            .band(1_800.0, 0.6)
            .seamless(0.2),
        0.05,
    )
}

pub(super) fn tyres() -> Tape {
    // A hump near 900 Hz, where tyres on asphalt are loudest.
    let seconds = 3.0;
    Tape::noise(seconds + 0.4, 181)
        .band(880.0, 0.8)
        .with(&Tape::noise(seconds + 0.4, 182).low(300.0), 0.5)
        .seamless(0.4)
        .shaped(|t| 0.85 + 0.3 * wander(t, seconds, 4.0, 181))
}

pub(super) fn tyres_wet() -> Tape {
    let seconds = 3.0;
    Tape::noise(seconds + 0.4, 191)
        .band(4_200.0, 0.4)
        .with(&Tape::noise(seconds + 0.4, 192).band(900.0, 0.7), 0.5)
        .seamless(0.4)
        .shaped(|t| 0.8 + 0.4 * wander(t, seconds, 5.0, 191))
}

pub(super) fn tyres_loose() -> Tape {
    // Earth pressed together, and small stones that turn over in it.
    let seconds = 3.0;
    let mut rolls = Tape::noise(seconds + 0.4, 194)
        .band(420.0, 0.5)
        .with(&Tape::noise(seconds + 0.4, 195).band(1_900.0, 0.5), 0.35);
    let stone = Tape::noise(0.05, 196)
        .band(2_300.0, 0.8)
        .struck(0.001, 0.009);
    for (at, size) in scattered(seconds, 40.0, 197) {
        rolls = rolls.with_at(&stone, at, 0.5 * size);
    }
    rolls
        .seamless(0.4)
        .shaped(|t| 0.75 + 0.5 * wander(t, seconds, 6.0, 194))
}

pub(super) fn skid() -> Tape {
    // Rubber that sticks and slips: two notes that waver, whole at the end.
    let seconds = 1.6;
    let howl = |hz: f32, waver: f32| {
        Tape::of(seconds, |t| {
            let turn = TAU * (hz * t + 2.2 * (TAU * waver * t / seconds).sin());
            turn.sin() + 0.5 * (2.0 * turn).sin() + 0.25 * (3.0 * turn).sin()
        })
    };
    howl(980.0, 3.0).with(&howl(1_170.0, 5.0), 0.7).with(
        &Tape::noise(seconds + 0.2, 201)
            .band(1_600.0, 0.7)
            .seamless(0.2),
        0.8,
    )
}

pub(super) fn hull_wash() -> Tape {
    let seconds = 4.0;
    Tape::noise(seconds + 0.5, 211)
        .band(620.0, 0.35)
        .with(&Tape::noise(seconds + 0.5, 212).band(2_800.0, 0.5), 0.3)
        .seamless(0.5)
        .shaped(|t| 0.5 + 0.8 * wander(t, seconds, 5.0, 212))
}

pub(super) fn air_rush() -> Tape {
    let seconds = 4.0;
    Tape::noise(seconds + 0.5, 221)
        .band(480.0, 0.4)
        .with(&Tape::noise(seconds + 0.5, 222).band(1_700.0, 0.6), 0.25)
        .seamless(0.5)
        .shaped(|t| 0.7 + 0.6 * wander(t, seconds, 3.0, 222))
}

pub(super) fn flutter() -> Tape {
    let seconds = 2.0;
    let flap = Tape::noise(0.09, 231).band(900.0, 0.5).struck(0.012, 0.018);
    let mut out = Tape::noise(seconds + 0.3, 232)
        .band(700.0, 0.4)
        .seamless(0.3)
        .shaped(|_| 0.25);
    let mut rng = SeededRng::new(233);
    for at in 0..26 {
        let late = rng.range(0.0, 0.03) as f32;
        let loud = 0.5 + rng.next_f64() as f32;
        out = out.round(&flap, at as f32 * seconds / 26.0 + late, loud);
    }
    out
}

pub(super) fn horn(seconds: f32, notes: [f32; 2]) -> Tape {
    // Two steel plates driven hard: many overtones, a shade apart.
    let overtones: Vec<f32> = (1..=18)
        .map(|over| {
            let hz = over as f32 * notes[0];
            // The bell of the horn favours 1 to 3 kHz.
            let favoured = 1.0 / (1.0 + ((hz - 1_700.0) / 1_300.0).powi(2));
            (0.25 + favoured) / (over as f32).sqrt()
        })
        .collect();
    let [low, high] = notes.map(|hz| Tape::tone(seconds, move |_| hz, &overtones));
    low.with(&high, 0.9).shaped(move |t| {
        let (into, out) = ((t / 0.015).min(1.0), ((seconds - t) / 0.04).clamp(0.0, 1.0));
        into * out
    })
}

pub(super) fn siren() -> Tape {
    // A wail: up quickly and down slowly, through a horn that favours the
    // middle of its range. One whole wail, so that it goes round.
    let (seconds, rises_s) = (4.5, 1.5);
    let pitch = move |t: f32| {
        let t = t % seconds;
        let up = if t < rises_s {
            t / rises_s
        } else {
            1.0 - (t - rises_s) / (seconds - rises_s)
        };
        let up = up.clamp(0.0, 1.0);
        650.0 * 2.0_f32.powf(1.1 * up * up * (3.0 - 2.0 * up))
    };
    Tape::tone(seconds + 0.06, pitch, &[1.0, 0.6, 0.45, 0.25, 0.18, 0.1]).seamless(0.06)
}

pub(super) fn air_brake() -> Tape {
    Tape::noise(1.0, 241)
        .band(5_200.0, 0.5)
        .struck(0.01, 0.2)
        .with(
            &Tape::noise(1.0, 242).band(1_500.0, 0.8).struck(0.002, 0.03),
            1.0,
        )
}

pub(super) fn door() -> Tape {
    let latch = Tape::ring(0.05, &[(1_900.0, 0.006, 1.0), (3_300.0, 0.003, 0.6)]);
    Tape::ring(
        0.4,
        &[(78.0, 0.05, 1.0), (165.0, 0.035, 0.9), (340.0, 0.018, 0.5)],
    )
    .with(&Tape::noise(0.4, 251).low(900.0).struck(0.001, 0.02), 1.2)
    .with_at(&latch, 0.018, 0.3)
}

pub(super) fn starter() -> Tape {
    // The starter drags the engine round, and then it catches.
    let whirr = Tape::tone(0.65, |t| 210.0 + 40.0 * t, &[0.8, 0.6, 0.7, 0.4, 0.3])
        .shaped(|t| 0.55 + 0.45 * (TAU * 9.0 * t).sin())
        .with(&Tape::noise(0.65, 261).band(1_400.0, 0.7), 0.4);
    let caught = car(1_500.0).struck(0.05, 0.35);
    Tape::blank(1.4)
        .with(&whirr, 1.0)
        .with_at(&caught, 0.6, 1.3)
}

pub(super) fn hum() -> Tape {
    // Mains at 60 Hz pulls iron 120 times a second.
    Tape::of(2.0, |t| {
        [
            (120.0, 1.0),
            (240.0, 0.7),
            (360.0, 0.45),
            (480.0, 0.2),
            (600.0, 0.15),
        ]
        .iter()
        .map(|(hz, loud)| (TAU * hz * t).sin() * loud)
        .sum()
    })
    .with(
        &{
            let mut spits = Tape::blank(2.0);
            for (at, size) in scattered(2.0, 30.0, 271) {
                let spit = Tape::noise(0.003, 272).struck(0.0003, 0.0007);
                spits = spits.round(&spit, at, size);
            }
            spits
        },
        0.25,
    )
}

/// An engine with six cylinders and little in its pipes, which sings where another drones.
pub(super) fn sporty(rpm: f32) -> Tape {
    engine(
        &Engine {
            rpm,
            fires: 3.0,
            uneven: 0.16,
            pipes: &[
                (140.0, 0.01, 0.7),
                (320.0, 0.009, 1.0),
                (780.0, 0.005, 1.0),
                (1_700.0, 0.003, 0.6),
            ],
            rattle: (0.3, 4_200.0),
            hum: 0.5,
            breath: 0.3,
        },
        1_801,
    )
    .driven(1.1)
}

pub(super) fn backing() -> Tape {
    // Half a second on, half a second off.
    Tape::tone(1.0, |_| 1_250.0, &[1.0, 0.12, 0.3, 0.05, 0.1])
        .shaped(|t| ((t - 0.02) / 0.006).clamp(0.0, 1.0) * ((0.5 - t) / 0.008).clamp(0.0, 1.0))
}

pub(super) fn garage_motor() -> Tape {
    // A small motor under the ceiling, a chain that ticks over its wheel, and rollers in
    // their tracks; the door bumps as it sets off and as it stops.
    let seconds = 3.2;
    let hum = Tape::tone(
        seconds,
        |t| 116.0 + 6.0 * (t * 3.0).min(1.0),
        &[0.7, 1.0, 0.5, 0.6, 0.2, 0.3],
    );
    let rollers = Tape::noise(seconds, 281)
        .band(700.0, 0.8)
        .shaped(|t| 0.6 + 0.4 * (TAU * 5.0 * t).sin());
    let link = Tape::ring(0.04, &[(1_300.0, 0.006, 1.0), (2_700.0, 0.004, 0.7)]);
    let mut out = hum.with(&rollers, 1.0);
    for at in 0..36 {
        out = out.with_at(&link, 0.1 + 0.08 * at as f32, 0.5);
    }
    let ends = |t: f32| (t / 0.06).min(1.0) * ((seconds - t) / 0.12).clamp(0.0, 1.0);
    let bump = Tape::ring(
        0.3,
        &[(92.0, 0.05, 1.0), (210.0, 0.03, 0.8), (480.0, 0.015, 0.4)],
    );
    out.shaped(ends)
        .with_at(&bump, 0.0, 0.8)
        .with_at(&bump, seconds - 0.32, 1.0)
}

pub(super) fn alarm_bell() -> Tape {
    // A hammer on a steel gong a dozen times a second, for as long as there is power.
    let (seconds, blows) = (2.0, 24);
    let gong = Tape::ring(
        0.9,
        &[
            (1_480.0, 0.25, 0.7),
            (2_310.0, 0.2, 1.0),
            (3_620.0, 0.12, 0.6),
            (5_150.0, 0.06, 0.3),
        ],
    );
    let mut out = Tape::blank(seconds);
    for at in 0..blows {
        out = out.round(&gong, seconds * at as f32 / blows as f32, 0.5);
    }
    out
}

pub(super) fn fire_horn() -> Tape {
    // Half a second on and half off three times, and a second more of quiet: what everywhere
    // in the country means that all must leave.
    Tape::tone(4.0, |_| 3_050.0, &[1.0, 0.3, 0.12]).shaped(|t| {
        let within = t % 1.0;
        let on = if t < 3.0 { 1.0 } else { 0.0 };
        on * ((within - 0.02) / 0.006).clamp(0.0, 1.0) * ((0.5 - within) / 0.008).clamp(0.0, 1.0)
    })
}

/// One cylinder with a short pipe: it barks where a motorcycle rumbles.
pub(super) fn dirt_bike(rpm: f32) -> Tape {
    engine(
        &Engine {
            rpm,
            fires: 0.5,
            uneven: 0.2,
            pipes: &[
                (190.0, 0.012, 0.8),
                (430.0, 0.009, 1.0),
                (980.0, 0.005, 0.8),
                (2_100.0, 0.003, 0.5),
            ],
            rattle: (0.5, 4_000.0),
            hum: 0.26,
            breath: 0.25,
        },
        1_901,
    )
    .driven(1.2)
}
