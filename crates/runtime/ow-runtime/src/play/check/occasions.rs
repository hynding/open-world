//! The headless check of days that are not like others.
//!
//! On one day people clean the beach: the player picks litter up, brings it to the tent and is
//! paid. On another people marry there, sit until it is over and dance after it. On the last
//! evening of October children go from door to door, and so does the player. On 4 July a parade
//! goes along the street without cars. Somebody drops their wallet, and the player gives it
//! back once and keeps it once; and a dog that has run off comes along to whoever looks for
//! it.

use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::server::OccasionWatch;
use ow_geo::Geodetic;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use ow_weather::WeatherKind;

/// The longest it may take until something is put out, in seconds.
const OUT_WITHIN_S: u32 = 20;
/// How high the beach is over the sea, in metres, how far south of the start the sea begins,
/// and how steep the sand goes down to it.
const BEACH_M: f64 = 2.0;
const SEA_SOUTH_M: f64 = 60.0;
const STEEP: f64 = 0.15;
/// How far north of the start the wide footpath runs, and how wide it is, in metres.
const PATH_NORTH_M: f64 = 70.0;
const PATH_WIDTH_M: f32 = 14.0;
/// How many days are tried for one on which it is this beach's turn.
const DAYS: u32 = 3;

/// What the check of such days measured.
#[derive(Debug, Clone, PartialEq)]
pub struct OccasionReport {
    /// How many pieces of litter lay on the beach.
    pub litter: usize,
    /// What the player was paid for two of them, in cents.
    pub paid_cents: i64,
    /// How many guests a wedding had.
    pub guests: usize,
    /// How many children and grown people went from door to door.
    pub trick_or_treaters: usize,
    /// How many went in the parade, and how many watched it.
    pub parade: (usize, usize),
    /// How far the first of the parade went in ten seconds, in metres.
    pub marched_m: f64,
    /// What whoever got their wallet back gave the player, in cents.
    pub thanks_cents: i64,
    /// What whoever got their dog back gave the player, in cents.
    pub reward_cents: i64,
    /// How many frames the sessions took.
    pub frames: u32,
}

type Rule = (&'static str, f64);

/// What is off in every session: it is not what is looked at.
const QUIET: [Rule; 12] = [
    ("traffic.density", 0.0),
    ("traffic.parked_share", 0.0),
    ("rescue.calls_an_hour", 0.0),
    ("wildlife.density", 0.0),
    ("ecology.plants", 0.0),
    ("street.buskers", 0.0),
    ("street.markets", 0.0),
    ("street.concerts", 0.0),
    ("street.films", 0.0),
    ("finds.wallet_every_s", 0.0),
    ("finds.dog_every_s", 0.0),
    ("street.yard_sales", 0.0),
];

fn begin(
    physics: Box<dyn PhysicsPort>,
    coast: Coast,
    days_on: u32,
    rules: &[Rule],
) -> Result<Session, String> {
    let mut session = Session::start(physics, coast, |config| {
        config.start_time = config
            .start_time
            .plus_seconds(f64::from(days_on) * 86_400.0);
        let _ = config
            .rules
            .set("weather.fixed", f64::from(WeatherKind::Clear.number()));
        for (rule, value) in QUIET.iter().chain(rules) {
            let _ = config.rules.set(rule, *value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    Ok(session)
}

/// Waits until the watch says that something is there.
fn wait(
    session: &mut Session,
    what: &str,
    is_there: impl Fn(&OccasionWatch) -> bool,
) -> Result<OccasionWatch, String> {
    for _ in 0..OUT_WITHIN_S {
        session.run(what, 1.0)?;
        let watch: OccasionWatch = resource(session);
        if is_there(&watch) {
            return Ok(watch);
        }
    }
    let watch: OccasionWatch = resource(session);
    Err(format!("{what} did not come about: {watch:?}"))
}

fn plan(session: &Session, at: Geodetic) -> (f64, f64) {
    session.around(&[at])[0]
}

/// Where the player stands.
fn here(session: &mut Session) -> Result<(f64, f64), String> {
    let now = session.run("standing there", 0.05)?;
    Ok((now.east_m, now.north_m))
}

/// The place nearest to where the player stands.
fn nearest(session: &mut Session, places: &[Geodetic]) -> Result<(f64, f64), String> {
    let here = here(session)?;
    let away = |at: &(f64, f64)| (at.0 - here.0).hypot(at.1 - here.1);
    let places = session.around(places).into_iter();
    places
        .min_by(|a, b| away(a).total_cmp(&away(b)))
        .ok_or("there is nothing there".to_owned())
}

/// Walks up to something and presses the use control, and says what the player was told.
fn uses(
    session: &mut Session,
    what: &str,
    (at, within_m): ((f64, f64), f64),
    offered: &str,
) -> Result<String, String> {
    walk_to(session, what, at, within_m, 120.0)?;
    session.set(|input| input.forward = 0.0);
    // What was said before is out of the way by then.
    session.run(what, 7.0)?;
    let prompt = session.status().prompt;
    expect(prompt.contains(offered), || {
        format!("{what}: it says {prompt:?} and not {offered:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run(what, 0.3)?;
    Ok(session.status().prompt)
}

fn flat_beach() -> Result<Coast, String> {
    Coast::shaped(super::RINGS, |_, north_m| {
        let from_sea_m = north_m + SEA_SOUTH_M;
        (from_sea_m * STEEP).clamp(-6.0, BEACH_M)
    })
}

/// Runs through such days with the adapter `physics` makes and reports how they went, or says
/// what went wrong.
pub fn check_occasions(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<OccasionReport, String> {
    let mut frames = 0;
    let on_the_beach = |rules: &[Rule], is_there: fn(&OccasionWatch) -> bool| {
        let mut fault = String::new();
        for day in 0..DAYS {
            let mut session = begin(physics(), flat_beach()?, day, rules)?;
            match wait(&mut session, "looking along the beach", is_there) {
                Ok(watch) => return Ok((session, watch)),
                Err(why) => fault = why,
            }
        }
        Err(fault)
    };

    // The clean-up.
    let rules = [
        ("beach.clean_up_days_a_week", 7.0),
        ("beach.weddings", 0.0),
        ("time.fixed_hour", 10.0),
    ];
    let (mut session, watch) = on_the_beach(&rules, |watch| !watch.clean_ups.is_empty())?;
    let litter = watch.litter.len();
    expect(litter >= 8, || format!("hardly any litter: {watch:?}"))?;
    let money_cents = session.status().money_cents;
    for pieces in 1..=2 {
        let watch: OccasionWatch = resource(&session);
        let at = nearest(&mut session, &watch.litter)?;
        let said = uses(
            &mut session,
            "to the litter",
            (at, 0.8),
            "pick up the litter",
        )?;
        expect(said.contains(&format!("You have {pieces} piece")), || {
            format!("nothing was picked up: {said:?}")
        })?;
    }
    let (tent, seaward_rad) = watch.clean_ups[0];
    let tent = plan(&session, tent);
    let before = (
        tent.0 + seaward_rad.sin() * 2.4,
        tent.1 + seaward_rad.cos() * 2.4,
    );
    let said = uses(
        &mut session,
        "to the tent",
        (before, 0.8),
        "hand in 2 pieces",
    )?;
    let paid_cents = session.status().money_cents - money_cents;
    let watch: OccasionWatch = resource(&session);
    expect(paid_cents == 200 && watch.handed_in == 2, || {
        format!("paid {paid_cents} cents and told {said:?}: {watch:?}")
    })?;
    frames += session.frames;

    // The wedding: first they sit, later they dance.
    let mut guests = 0;
    for (hour, dances) in [(15.5, false), (18.0, true)] {
        let rules = [
            ("beach.wedding_days_a_week", 7.0),
            ("beach.clean_ups", 0.0),
            ("time.fixed_hour", hour),
        ];
        let (mut session, watch) = on_the_beach(&rules, |watch| !watch.weddings.is_empty())?;
        guests = watch.guests.0;
        expect(guests >= 10, || format!("hardly any guests: {watch:?}"))?;
        expect((watch.guests.1 > guests / 2) == dances, || {
            format!("at {hour} so many dance: {watch:?}")
        })?;
        if !dances {
            let (at, seaward_rad) = watch.weddings[0];
            let at = plan(&session, at);
            // Beside the couple, round the chairs.
            let spot = |right_m: f64, ahead_m: f64| {
                let (sin, cos) = seaward_rad.sin_cos();
                (
                    at.0 + cos * right_m + sin * ahead_m,
                    at.1 - sin * right_m + cos * ahead_m,
                )
            };
            walk_to(&mut session, "to the wedding", spot(-6.0, -2.0), 1.0, 120.0)?;
            walk_to(&mut session, "past the guests", spot(-6.0, 3.3), 0.8, 60.0)?;
            uses(
                &mut session,
                "to the couple",
                (spot(-3.2, 3.3), 0.6),
                "wish them well",
            )?;
            let watch: OccasionWatch = resource(&session);
            expect(watch.wished == 1, || {
                format!("nobody was wished well: {watch:?}")
            })?;
        }
        frames += session.frames;
    }

    // The last evening of October.
    let mut coast = Coast::with_many_houses()?;
    coast.homes = true;
    let rules = [
        ("holiday.every_day", 2.0),
        ("holiday.house_share", 1.0),
        ("time.fixed_hour", 18.5),
    ];
    let mut session = begin(physics(), coast, 0, &rules)?;
    let watch = wait(&mut session, "children in the street", |watch| {
        !watch.trick_or_treaters.is_empty() && !watch.treat_doors.is_empty()
    })?;
    let trick_or_treaters = watch.trick_or_treaters.len();
    expect(session.status().holiday == 2, || {
        format!("it is no holiday: {:?}", session.status())
    })?;
    let door = nearest(&mut session, &watch.treat_doors)?;
    let said = uses(&mut session, "to a door", (door, 0.7), "trick or treat")?;
    let watch: OccasionWatch = resource(&session);
    expect(watch.treats == 1, || {
        format!("no sweets, but {said:?}: {watch:?}")
    })?;
    session.run("standing there", 7.0)?;
    let prompt = session.status().prompt;
    expect(!prompt.contains("trick or treat"), || {
        "the same house gives sweets twice".to_owned()
    })?;
    frames += session.frames;

    // The parade, with a wallet that is dropped among those who come by.
    let street = |rules: &[Rule]| {
        let mut coast = Coast::with_town()?;
        coast.footpath_north_m = Some(PATH_NORTH_M);
        coast.footpath_width_m = PATH_WIDTH_M;
        let mut all = vec![("time.fixed_hour", 12.0), ("finds.not_before_s", 0.0)];
        all.extend(rules);
        begin(physics(), coast, 0, &all)
    };
    let mut session = street(&[("holiday.every_day", 1.0)])?;
    let watch = wait(&mut session, "a parade", |watch| !watch.marching.is_empty())?;
    let parade = (watch.marching.len(), watch.watching);
    expect(parade.0 >= 20 && parade.1 >= 5, || {
        format!("hardly anybody in it: {watch:?}")
    })?;
    let first = watch.marching[0].to_ecef();
    session.run("watching it", 10.0)?;
    let watch: OccasionWatch = resource(&session);
    let marched_m = watch.marching[0].to_ecef().distance(first);
    expect((4.0..12.0).contains(&marched_m), || {
        format!("the first of the parade went {marched_m:.1} m in 10 s")
    })?;
    frames += session.frames;

    // One wallet is given back and another kept.
    let dropped = [
        ("finds.wallet_every_s", 4.0),
        ("finds.thanks_share", 0.5),
        ("finds.wallet_for_s", 40.0),
    ];
    let mut had_cents = [0; 2];
    for (had, gives_back) in had_cents.iter_mut().zip([true, false]) {
        let mut session = street(&dropped)?;
        let watch = wait(&mut session, "a wallet dropped", |watch| {
            !watch.wallets.is_empty()
        })?;
        let at = plan(&session, watch.wallets[0].0);
        let money_cents = session.status().money_cents;
        walk_to(&mut session, "to the wallet", at, 0.8, 120.0)?;
        session.set(|input| input.use_presses += 1);
        session.run("picking it up", 0.3)?;
        let said = session.status().prompt;
        expect(said.contains("The wallet of"), || {
            format!("nothing was picked up: {said:?}")
        })?;
        for _ in 0..100 {
            let watch: OccasionWatch = resource(&session);
            if watch.given_back != (0, 0) {
                break;
            }
            let loser = nearest(&mut session, &watch.losers)
                .ok()
                .filter(|_| gives_back);
            if let Some(at) = loser {
                let here = here(&mut session)?;
                let way = (at.0 - here.0, at.1 - here.1);
                session.set(|input| {
                    input.heading_rad = way.0.atan2(way.1) as f32;
                    input.forward = 1.0;
                    input.sprint = true;
                });
                if way.0.hypot(way.1) < 2.4 {
                    session.set(|input| input.use_presses += 1);
                }
            } else {
                session.set(|input| input.forward = 0.0);
            }
            session.run("having it", 0.5)?;
        }
        let watch: OccasionWatch = resource(&session);
        let wanted = if gives_back { (1, 0) } else { (0, 1) };
        expect(watch.given_back == wanted, || {
            format!("the wallet came to something else: {watch:?}")
        })?;
        *had = session.status().money_cents - money_cents;
        frames += session.frames;
    }
    let [thanks_cents, kept_cents] = had_cents;
    expect(kept_cents > thanks_cents && thanks_cents > 0, || {
        format!("{kept_cents} cents kept and {thanks_cents} given")
    })?;

    // A dog that has run off comes along to whoever looks for it.
    let mut session = street(&[("finds.dog_every_s", 4.0)])?;
    let watch = wait(&mut session, "a dog alone", |watch| {
        !watch.lost_dogs.is_empty()
    })?;
    let places = session.around(&[watch.lost_dogs[0].0, watch.lost_dogs[0].1]);
    let money_cents = session.status().money_cents;
    let said = uses(
        &mut session,
        "to the dog",
        (places[0], 1.2),
        "the dog's collar",
    )?;
    expect(said.contains("Somebody calls that name"), || {
        format!("the tag says nothing: {said:?}")
    })?;
    walk_to(&mut session, "to its owner", places[1], 2.0, 200.0)?;
    session.run("until the dog is there", 4.0)?;
    let watch: OccasionWatch = resource(&session);
    let reward_cents = session.status().money_cents - money_cents;
    expect(watch.dogs_brought == 1 && reward_cents > 0, || {
        format!("{reward_cents} cents for the dog: {watch:?}")
    })?;
    frames += session.frames;

    Ok(OccasionReport {
        litter,
        paid_cents,
        guests,
        trick_or_treaters,
        parade,
        marched_m,
        thanks_cents,
        reward_cents,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn days_that_are_not_like_others_are_kept() {
        let report = check_occasions(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.thanks_cents > 0, "{report:?}");
    }
}
