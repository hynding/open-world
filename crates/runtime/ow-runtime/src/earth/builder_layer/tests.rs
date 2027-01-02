use super::*;

const SIZE: Viewport = Viewport {
    width_px: 1600,
    height_px: 900,
    scale_factor: 1.0,
};
const LENS_RAD: f64 = 1.0;

fn flight() -> Flight {
    Flight::over(Geodetic::from_degrees(34.0, -118.5, 20.0), 0.0)
}

fn frame(flight: &mut Flight, input: &[InputEvent]) -> Vec<Key> {
    let subject = Geodetic::from_degrees(34.0, -118.5, 20.0).to_ecef();
    let site = Site {
        ground_m: &|_, _| Some(20.0),
        wall_m: &|_, _| None,
        top_m: &|_| None,
        own: &|_, _, _| None,
        stands: &|_| false,
    };
    let tools = flight.frame(input, Steering::default(), 0.1, subject, &site);
    let key = |tool| match tool {
        Tool::Key(key) => key,
        Tool::Click => Key::Space,
    };
    tools.into_iter().map(key).collect()
}

fn press(key: Key, pressed: bool) -> InputEvent {
    InputEvent::Key { key, pressed }
}

#[test]
fn the_camera_goes_where_the_keys_say_and_stays_near_and_above_the_ground() {
    let mut flight = flight();
    let from = flight.pose.position;
    assert!(frame(&mut flight, &[press(Key::W, true)]).is_empty());
    let to = flight.pose.position;
    let north_m = -LocalFrame::at(from).to_local(to.to_ecef()).z;
    assert!((north_m - SPEED_M_S * 0.1).abs() < 0.01, "{north_m}");
    for _ in 0..600 {
        frame(&mut flight, &[]);
    }
    let start = Geodetic::from_degrees(34.0, -118.5, 20.0).to_ecef();
    let far_m = flight.pose.position.to_ecef().distance(start);
    assert!(far_m <= REACH_M + 1.0, "{far_m}");
    frame(&mut flight, &[press(Key::W, false), press(Key::Q, true)]);
    for _ in 0..100 {
        frame(&mut flight, &[]);
    }
    assert!((flight.pose.position.height_m - 20.0 - LEAST_HEIGHT_M).abs() < 0.01);
}

#[test]
fn a_click_is_for_the_place_and_a_drag_looks_around() {
    let button = |pressed| InputEvent::PointerButton {
        button: PointerButton::Primary,
        pressed,
    };
    let mut flight = flight();
    let at = InputEvent::PointerAt { x: 800.0, y: 450.0 };
    assert_eq!(
        frame(&mut flight, &[at, button(true), button(false)]),
        [Key::Space]
    );
    let before = flight.pose;
    let moved = InputEvent::PointerMoved { dx: 100.0, dy: 0.0 };
    assert!(frame(&mut flight, &[button(true), moved]).is_empty());
    assert!(flight.is_looking());
    assert!(frame(&mut flight, &[button(false)]).is_empty());
    assert!(flight.pose.heading_rad > before.heading_rad);
    // Keys that do not move it are for the place.
    assert_eq!(frame(&mut flight, &[press(Key::R, true)]), [Key::R]);
}

#[test]
fn the_look_through_the_middle_is_the_way_the_camera_looks() {
    let flight = flight();
    let middle = flight.along(SIZE, LENS_RAD, None);
    let same = flight.along(SIZE, LENS_RAD, Some((800.0, 450.0)));
    assert!((middle - same).length() < 1e-9);
    let local = LocalFrame::at(flight.pose.position).direction_to_local(middle);
    assert!((local.y - BEGINS_PITCH_RAD.sin()).abs() < 1e-6);
    let above = flight.along(SIZE, LENS_RAD, Some((800.0, 0.0)));
    let above = LocalFrame::at(flight.pose.position).direction_to_local(above);
    assert!((above.y.asin() - (BEGINS_PITCH_RAD + 0.5)).abs() < 1e-6);
}

#[test]
fn words_are_broken_to_fit() {
    let line = "one two three four five six seven eight nine ten";
    let lines = broken(line, 120.0);
    assert!(lines.len() > 2);
    assert!(
        lines
            .iter()
            .all(|line| text_width_px(line, WORDS_PX) <= 120.0)
    );
    assert_eq!(lines.join(" "), line);
}
