//! Checks of what a material may be: each kind is taken, and refused where it says what cannot be.

use super::white;
use crate::report::{Report, ensure_err, must};
use ow_port_render::*;

/// Runs them.
pub(super) fn check_materials(port: &mut dyn RenderPort, report: &mut Report) {
    report.check("a material may have gaps and lie a little nearer", || {
        gaps(port)
    });
    report.check("water ripples and swells as far as that can be", || {
        water(port)
    });
    report.check(
        "ground has a grain, and the sea foam, as far as that can be",
        || ground(port),
    );
    report.check("walls have depth and rooms as far as that can be", || {
        walls(port)
    });
    report.check("leaves sway, and things have a finish and make way", || {
        finishes(port)
    });
}

fn gaps(port: &mut dyn RenderPort) -> Result<(), String> {
    let leaves = must(
        port.create_material(MaterialDesc {
            alpha_cutoff: 0.5,
            double_sided: true,
            ..MaterialDesc::default()
        }),
        "create a material with gaps",
    )?;
    must(
        port.destroy_material(leaves),
        "destroy a material with gaps",
    )?;
    ensure_err(
        port.create_material(MaterialDesc {
            alpha_cutoff: 1.5,
            ..MaterialDesc::default()
        }),
        "a material with gaps where alpha is above 1",
    )?;
    let biased = must(
        port.create_material(MaterialDesc {
            depth_bias_fraction: 0.002,
            ..MaterialDesc::default()
        }),
        "a material with a depth bias",
    )?;
    must(port.destroy_material(biased), "destroy_material")?;
    Ok(())
}

fn water(port: &mut dyn RenderPort) -> Result<(), String> {
    let ripple = Ripple {
        turns: [3.0, -2.0],
        steepness: 0.1,
        period_s: 2.0,
        phase_rad: 1.0,
    };
    let rippled = |ripple: Ripple, trains: usize| MaterialDesc {
        ripples: vec![ripple; trains],
        ..MaterialDesc::default()
    };
    let water = must(
        port.create_material(rippled(ripple, MAX_RIPPLES)),
        "a material with ripples",
    )?;
    must(port.destroy_material(water), "destroy_material")?;
    ensure_err(
        port.create_material(rippled(ripple, MAX_RIPPLES + 1)),
        "a material with too many trains of ripples",
    )?;
    let still = Ripple {
        period_s: 0.0,
        ..ripple
    };
    ensure_err(
        port.create_material(rippled(still, 1)),
        "ripples that take no time to pass",
    )?;
    let swell = Swell {
        turns: [4.0, 1.0],
        share: 0.2,
        period_s: 8.0,
        phase_rad: 1.0,
    };
    let swelling = |swell: Swell, trains: usize| MaterialDesc {
        swell: vec![swell; trains],
        swell_room_m: 5.0,
        ..MaterialDesc::default()
    };
    let sea = must(
        port.create_material(swelling(swell, MAX_SWELL)),
        "a material with swell",
    )?;
    must(port.destroy_material(sea), "destroy_material")?;
    ensure_err(
        port.create_material(swelling(swell, MAX_SWELL + 1)),
        "a material with too many trains of swell",
    )?;
    ensure_err(
        port.create_material(swelling(
            Swell {
                share: f32::NAN,
                ..swell
            },
            1,
        )),
        "swell of no height that can be",
    )?;
    ensure_err(
        port.create_material(MaterialDesc {
            swell_fades_m: [200.0, 100.0],
            ..swelling(swell, 1)
        }),
        "swell that is gone before it fades",
    )?;
    Ok(())
}

fn ground(port: &mut dyn RenderPort) -> Result<(), String> {
    let grain = Grain {
        metres_per_uv: [500.0, 600.0],
        depth: 0.4,
        fades_m: [30.0, 60.0],
        slabs: Some(Slabs {
            from_u: 100.0,
            long_m: 1.5,
            boards_m: 0.25,
        }),
        bluffs: Some(Bluffs {
            up: [0.0, 1.0, 0.0],
            foot_m: 40.0,
            steep: [0.6, 1.1],
            from_m: [200.0, 0.0],
        }),
        shallows: Some(Shallows {
            up: [0.0, 1.0, 0.0],
            foot_m: -3.0,
            metres_per_uv: [500.0, 600.0],
            from_m: [12.0, 0.0],
        }),
    };
    let grained = |grain: Grain| MaterialDesc {
        grain: Some(grain),
        ..MaterialDesc::default()
    };
    let ground = must(
        port.create_material(grained(grain)),
        "a material with grain",
    )?;
    must(port.destroy_material(ground), "destroy_material")?;
    ensure_err(
        port.create_material(grained(Grain {
            depth: 1.5,
            ..grain
        })),
        "grain that is deeper than its colour",
    )?;
    ensure_err(
        port.create_material(grained(Grain {
            metres_per_uv: [0.0, 600.0],
            ..grain
        })),
        "grain on a surface of no size",
    )?;
    ensure_err(
        port.create_material(grained(Grain {
            slabs: Some(Slabs {
                from_u: 100.0,
                long_m: 0.0,
                boards_m: 0.25,
            }),
            ..grain
        })),
        "slabs of no length",
    )?;
    ensure_err(
        port.create_material(grained(Grain {
            bluffs: Some(Bluffs {
                up: [0.0; 3],
                foot_m: 0.0,
                steep: [0.6, 1.1],
                from_m: [200.0, 0.0],
            }),
            ..grain
        })),
        "bluffs with no way up",
    )?;
    ensure_err(
        port.create_material(grained(Grain {
            shallows: Some(Shallows {
                up: [0.0, 1.0, 0.0],
                foot_m: f32::NAN,
                metres_per_uv: [500.0, 600.0],
                from_m: [12.0, 0.0],
            }),
            ..grain
        })),
        "a sea floor of no depth that can be",
    )?;
    let foaming = |share: f32| MaterialDesc {
        foam: Some(Foam {
            share,
            metres_per_uv: [500.0, 600.0],
        }),
        ..MaterialDesc::default()
    };
    let sea = must(port.create_material(foaming(1.0)), "a material with foam")?;
    must(port.destroy_material(sea), "destroy_material")?;
    ensure_err(
        port.create_material(foaming(1.5)),
        "more foam than there is",
    )?;
    Ok(())
}

fn walls(port: &mut dyn RenderPort) -> Result<(), String> {
    let relief = Relief {
        deep_m: 0.1,
        level: 0.8,
        moves_m: [20.0, 30.0],
        fades_m: [40.0, 60.0],
        rooms: None,
    };
    let rooms = Rooms {
        cells: [16.0, 24.0],
        deep_m: 4.0,
        fades_m: [30.0, 40.0],
        varies: 0.4,
    };
    let depths = must(
        port.create_texture(TextureData {
            format: TextureFormat::Rgba8Linear,
            ..white()
        }),
        "a picture of depths",
    )?;
    let deep = |relief: Relief, picture: bool| MaterialDesc {
        roughness_texture: picture.then_some(depths),
        relief: Some(relief),
        ..MaterialDesc::default()
    };
    let wall = must(
        port.create_material(deep(relief, true)),
        "a material with relief",
    )?;
    must(port.destroy_material(wall), "destroy_material")?;
    ensure_err(
        port.create_material(deep(relief, false)),
        "relief without a picture of it",
    )?;
    ensure_err(
        port.create_material(deep(
            Relief {
                deep_m: 0.0,
                ..relief
            },
            true,
        )),
        "relief of no depth",
    )?;
    ensure_err(
        port.create_material(deep(
            Relief {
                fades_m: [60.0, 40.0],
                ..relief
            },
            true,
        )),
        "relief that is gone before it fades",
    )?;
    let with_rooms = |rooms: Rooms| {
        let relief = Relief {
            rooms: Some(rooms),
            ..relief
        };
        deep(relief, true)
    };
    let windows = must(
        port.create_material(with_rooms(rooms)),
        "a material with rooms behind its windows",
    )?;
    must(port.destroy_material(windows), "destroy_material")?;
    for (rooms, what) in [
        (
            Rooms {
                deep_m: 0.0,
                ..rooms
            },
            "rooms of no depth",
        ),
        (
            Rooms {
                cells: [0.0, 24.0],
                ..rooms
            },
            "a picture without cells",
        ),
        (
            Rooms {
                varies: 1.5,
                ..rooms
            },
            "more windows that differ than there are",
        ),
    ] {
        ensure_err(port.create_material(with_rooms(rooms)), what)?;
    }
    must(port.destroy_texture(depths), "destroy_texture")?;
    Ok(())
}

fn finishes(port: &mut dyn RenderPort) -> Result<(), String> {
    let swaying = |sway_m: f32| MaterialDesc {
        sway_m,
        ..MaterialDesc::default()
    };
    let leaf = must(port.create_material(swaying(0.4)), "a material that sways")?;
    must(port.destroy_material(leaf), "destroy_material")?;
    ensure_err(
        port.create_material(swaying(f32::NAN)),
        "a material that sways by no distance that can be",
    )?;
    for finish in [
        Finish::Skin,
        Finish::Cloth,
        Finish::Denim,
        Finish::Hair,
        Finish::Lacquer,
        Finish::Glass,
    ] {
        let finished = |alpha_blend: bool| MaterialDesc {
            finish: Some(finish),
            alpha_blend,
            ..MaterialDesc::default()
        };
        let made = must(
            port.create_material(finished(finish == Finish::Glass)),
            "a material with a finish",
        )?;
        must(port.destroy_material(made), "destroy_material")?;
        if finish == Finish::Glass {
            ensure_err(
                port.create_material(finished(false)),
                "clear glass that hides what is behind it",
            )?;
        }
    }
    let clear = |clear_within_m: f32| MaterialDesc {
        clear_within_m,
        ..MaterialDesc::default()
    };
    let thinned = must(
        port.create_material(clear(1.2)),
        "a material left out right before the camera",
    )?;
    must(port.destroy_material(thinned), "destroy_material")?;
    ensure_err(
        port.create_material(clear(-1.0)),
        "a material left out within less than nothing",
    )?;
    Ok(())
}
