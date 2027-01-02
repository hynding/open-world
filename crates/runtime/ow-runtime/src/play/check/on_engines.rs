//! What every physics engine has to let the game do, written once.
//!
//! [`play_checks`](crate::play_checks) makes one test of each check of play. The tests of an
//! adapter name its engine and have them all, so a new check is added here and nowhere else.
//!
//! The tests stand in the order of the names of their checks. Put a new one where its name
//! belongs rather than at the end: two branches that each add one then seldom meet.

use ow_port_physics::PhysicsPort;

/// A physics engine, as the checks of play take it.
pub type Engine = Box<dyn PhysicsPort>;

/// Makes a test of each check of play on a physics engine.
///
/// `engine` gives a new engine in a box each time it is worked out. The module the tests go
/// into needs nothing else in scope.
#[macro_export]
macro_rules! play_checks {
    ($engine:expr) => {
        use $crate::play::check::*;

        #[test]
        fn company_rides_sails_and_crosses_over() {
            check_along(|| $engine).unwrap();
        }

        #[test]
        fn animals_are_solid_flee_and_get_up_after_a_car_has_hit_them() {
            let report = check_animals(|| $engine).unwrap();
            assert!(report.solid >= 1, "{report:?}");
            assert!(report.dog_rounded >= 1, "{report:?}");
        }

        #[test]
        fn a_bench_and_a_cabin_come_apart_by_hand() {
            let report = check_apart(|| $engine).unwrap();
            println!("{report:?}");
        }

        #[test]
        fn people_in_a_clinic_answer_what_they_are_asked() {
            let report = check_asking(|| $engine).unwrap();
            assert!(report.typed == 5 && report.answered > 12, "{report:?}");
        }

        #[test]
        fn a_driver_who_comes_the_wrong_way_turns_round() {
            let report = check_astray($engine).unwrap();
            assert!(report.stopped_m > 4.0, "{report:?}");
        }

        #[test]
        fn someone_sits_down_to_rest() {
            check_bench(|| $engine).unwrap();
        }

        #[test]
        fn a_boat_is_taken_off_its_berth_and_goes_back() {
            let report = check_berth($engine).unwrap();
            assert!(report.went_m > 15.0, "{report:?}");
        }

        #[test]
        fn a_power_cut_stops_the_wheel_and_the_lights() {
            let report = check_blackout(|| $engine).unwrap();
            assert!(report.took_turns > 0, "{report:?}");
        }

        #[test]
        fn gathered_gas_goes_off() {
            let report = check_blast(|| $engine).unwrap();
            assert!(report.thrown_m < 15.0, "{report:?}");
        }

        #[test]
        fn the_police_close_the_road_ahead_of_who_drives_on() {
            let report = check_block(|| $engine).unwrap();
            println!("{report:?}");
            // The cars are solid: nobody drives through them.
            assert!(report.past_m < 6.0, "{report:?}");
        }

        #[test]
        fn a_swimmer_climbs_onto_a_boat_and_stands_on_its_deck() {
            let report = check_boat_deck(|| $engine).unwrap();
            assert!(report.stood_m.is_some_and(|up| up > 0.1), "{report:?}");
        }

        #[test]
        fn a_boat_is_towed_behind_a_motorboat() {
            let report = check_boat_tow(|| $engine).unwrap();
            assert!(report.went_m > 25.0, "{report:?}");
        }

        #[test]
        fn a_diver_a_surfer_and_a_swinger_see_their_own_moves_at_once() {
            let report = check_body_lead(|| $engine).unwrap();
            assert!(report.swing.is_some(), "{report:?}");
        }

        #[test]
        fn a_car_knocks_a_hole_in_a_timber_wall_and_is_stopped_by_it() {
            let report = check_breach(|| $engine).unwrap();
            assert_eq!(report.holes, 1, "{report:?}");
            assert!(report.pieces >= 2, "{report:?}");
            // The wall is still solid: the car does not carry on through it.
            assert!(report.after_m_s < 3.0, "{report:?}");
        }

        #[test]
        fn a_car_breaks_down_and_a_player_gets_it_going() {
            let report = check_breakdown(|| $engine).unwrap();
            assert!(report.rounded >= 2 && report.paid_cents > 0, "{report:?}");
        }

        #[test]
        fn a_car_and_traffic_go_over_a_bridge_and_under_it() {
            let report = check_bridge(|| $engine).unwrap();
            assert!(report.driven_at_m.is_some(), "{report:?}");
        }

        #[test]
        fn a_fire_engine_puts_out_burning_trees() {
            let report = check_brigade(|| $engine).unwrap();
            assert_eq!(report.put_out, 3, "{report:?}");
        }

        #[test]
        fn a_part_of_a_bridge_falls_with_who_is_on_it() {
            let report = check_broken_bridge(|| $engine).unwrap();
            assert!(report.rode_down_m.is_some_and(|m| m > 1.0), "{report:?}");
        }

        #[test]
        fn a_car_brings_a_shelter_down() {
            let report = check_broken_landmark(|| $engine).unwrap();
            println!("{report:?}");
            assert!(report.kept_m_s > 3.0, "{report:?}");
        }

        #[test]
        fn a_bucket_of_water_puts_out_a_fire() {
            let report = check_bucket($engine).unwrap();
            assert!(report.put_out > 0, "{report:?}");
        }

        #[test]
        fn a_player_rides_a_bus() {
            let report = check_bus(|| $engine).unwrap();
            assert!(report.rode_m > 80.0, "{report:?}");
        }

        #[test]
        fn a_bus_of_its_line_comes() {
            let report = check_bus_line(|| $engine).unwrap();
            assert!(report.waited_s < 180.0, "{report:?}");
        }

        #[test]
        fn people_stop_for_music_on_the_street() {
            check_buskers(|| $engine).unwrap();
        }

        #[test]
        fn players_are_told_what_breaks_and_not_all_that_is_broken_again() {
            let report = check_busy_world($engine).unwrap();
            assert!(report.changes_bytes < report.whole_bytes, "{report:?}");
        }

        #[test]
        fn a_cab_comes_and_drives_a_player() {
            let report = check_cab(|| $engine).unwrap();
            assert!(report.took_s.1 > 10.0, "{report:?}");
        }

        #[test]
        fn somebody_rings_up_about_what_came_of_an_earlier_mission() {
            let report = check_calls(|| $engine).unwrap();
            assert_ne!(report.endings[0], report.endings[1], "{report:?}");
        }

        #[test]
        fn people_are_calmed_and_held_back_and_an_arrow_goes_through_a_fence() {
            let report = check_calming(|| $engine).unwrap();
            assert!(report.stung >= 1, "{report:?}");
            assert!(report.went_through.is_some(), "{report:?}");
        }

        #[test]
        fn a_player_sleeps_in_a_tent() {
            check_camp($engine).unwrap();
        }

        #[test]
        fn cars_burn_and_a_crew_closes_the_street_and_puts_one_out() {
            let report = check_car_fire(|| $engine).unwrap();
            assert!(report.lengths >= 8, "{report:?}");
        }

        #[test]
        fn each_kind_of_car_drives_its_own_way() {
            let report = check_car_kinds(|| $engine).unwrap();
            assert_eq!(report.drives.len(), 4, "{report:?}");
        }

        #[test]
        fn a_car_goes_up_a_garage_and_the_wall_holds_it() {
            let report = check_car_ramps($engine).unwrap();
            assert!(report.driven.is_some(), "{report:?}");
        }

        #[test]
        fn a_car_is_driven_through_a_car_wash() {
            let report = check_car_wash(|| $engine).unwrap();
            assert!(report.cost_cents > 0, "{report:?}");
        }

        #[test]
        fn a_player_rides_a_carousel() {
            let report = check_carousel(|| $engine).unwrap();
            assert!(report.carried_m > 1.0, "{report:?}");
            assert!(report.rose_m > 0.3, "{report:?}");
        }

        #[test]
        fn panels_go_up_hold_one_another_and_break() {
            let report = check_carpentry(|| $engine).unwrap();
            assert!(report.climbed_m > 0.8, "{report:?}");
        }

        #[test]
        fn people_walk_into_caves_and_over_them_and_swim_through_arches() {
            let report = check_caves(|| $engine).unwrap();
            assert!(
                report.under_m > 9.0 && report.past_end_m > -1.0,
                "{report:?}"
            );
            assert!(report.wall_m > 1.5, "{report:?}");
        }

        #[test]
        fn cars_stop_before_a_school_and_people_move_house() {
            let report = check_changes(|| $engine).unwrap();
            assert!(report.cars.0 > report.cars.1, "{report:?}");
        }

        #[test]
        fn an_electric_car_is_charged_at_a_street_light() {
            let report = check_charging(|| $engine).unwrap();
            assert!(report.speed_m_s > 8.0, "{report:?}");
        }

        #[test]
        fn ledges_are_climbed_and_fences_vaulted() {
            let report = check_climb(|| $engine).unwrap();
            assert!((report.stood_m - 2.1).abs() < 0.5, "{report:?}");
        }

        #[test]
        fn a_cabin_falls_into_a_heap_that_can_be_walked_on() {
            let report = check_collapse(|| $engine).unwrap();
            assert!(report.walked_in_m > 1.0, "{report:?}");
            println!("{report:?}");
        }

        #[test]
        fn a_garbage_truck_empties_the_bins_of_a_street() {
            let report = check_collection(|| $engine).unwrap();
            assert!(report.houses >= 7, "{report:?}");
        }

        #[test]
        fn a_car_run_into_in_traffic_stops_or_is_a_wreck() {
            let report = check_collide(|| $engine).unwrap();
            assert!(report.closing_m_s >= 1.5, "{report:?}");
            assert!(report.moved_while_stopped_m < 0.05, "{report:?}");
        }

        #[test]
        fn someone_comes_along_and_people_remember() {
            check_company(|| $engine).unwrap();
        }

        #[test]
        fn a_band_plays_on_a_solid_stage() {
            check_concert(|| $engine).unwrap();
        }

        #[test]
        fn motorcycles_boats_and_aircraft_burn_too() {
            let report = check_craft_fire(|| $engine).unwrap();
            assert!(report.mended_cents > 0, "{report:?}");
        }

        #[test]
        fn whatever_a_player_moves_in_answers_at_once() {
            let report = check_craft_lead(|| $engine).unwrap();
            assert_eq!(report.legs.len(), 7, "{report:?}");
        }

        #[test]
        fn motorcycles_boats_and_aircraft_burn() {
            let report = check_craft_fire(|| $engine).unwrap();
            assert!(report.sank_after_s > 14.0, "{report:?}");
        }

        #[test]
        fn a_car_crashed_through_trees_is_damaged_and_mended() {
            let report = check_crash($engine).unwrap();
            assert!(
                report.car_left < 0.97 && report.driver_lost > 0.0,
                "{report:?}"
            );
            assert!(report.mending_cents > 0, "{report:?}");
        }

        #[test]
        fn people_cross_with_care() {
            let report = check_crossing(|| $engine).unwrap();
            assert!(report.people.crossed > 0, "{report:?}");
        }

        #[test]
        fn a_hundred_players_share_a_place() {
            // The server's ticks are timed by this test's clock while the
            // crowd walks; the check itself reads none.
            let began = std::time::Instant::now();
            let report =
                check_crowd_timed(|| $engine, Box::new(move || began.elapsed().as_secs_f64()))
                    .unwrap();
            assert_eq!(report.players, CROWD, "{report:?}");
            assert_eq!(report.fewest_shown, CROWD - 1, "{report:?}");
            assert!(report.bytes_per_second.1 < 72_000.0, "{report:?}");
            assert!(report.nearest_apart_m < 2.5, "{report:?}");
            // An optimised build must keep up: a tick of a hundred players
            // inside the sixtieth of a second it stands for. An unoptimised
            // one is not held to it.
            if !cfg!(debug_assertions) {
                assert!(
                    report
                        .server_tick_s
                        .is_some_and(|(mean_s, _)| mean_s < 1.0 / 60.0),
                    "{report:?}"
                );
            }
        }

        #[test]
        fn a_rider_pedals_sprints_tires_and_coasts() {
            let report = check_cycle($engine).unwrap();
            assert!(report.sprint_m_s > report.ease_m_s * 1.4, "{report:?}");
            assert!(report.spent_m_s < report.sprint_m_s, "{report:?}");
            assert!(report.coast_m_s > report.ease_m_s, "{report:?}");
        }

        #[test]
        fn people_shop_come_home_and_meet() {
            let report = check_daily(|| $engine).unwrap();
            assert!(report.inside >= 1 && report.hid >= 1, "{report:?}");
        }

        #[test]
        fn a_felled_tree_stays_down_through_a_dropped_tile_and_a_save() {
            let report = check_damage(|| $engine).unwrap();
            assert!(report.felled >= 1 && report.pieces >= 2, "{report:?}");
            // The trunk is solid here, and still the car goes on through it.
            assert!(
                report.kept_m_s > 1.0 && report.kept_m_s < report.struck_at_m_s,
                "{report:?}"
            );
        }

        #[test]
        fn a_day_passes_with_weather_people_and_traffic() {
            let report = check_day(|| $engine).unwrap();
            assert_eq!(report.hours.len(), 24);
            assert!(report.weather.len() >= 3, "{report:?}");
            assert!(
                report.people_in_storm_and_clear.0 < report.people_in_storm_and_clear.1,
                "{report:?}"
            );
            assert!(
                report.cars_most_and_night.0 > report.cars_most_and_night.1,
                "{report:?}"
            );
        }

        #[test]
        fn whoever_dies_goes_on_as_somebody_else_or_begins_again() {
            let report = check_death(|| $engine).unwrap();
            assert!(
                report.goes_on_m > 1.0 && report.pocket_cents > 0,
                "{report:?}"
            );
        }

        #[test]
        fn a_start_and_a_save_stand_on_the_deck() {
            let report = check_deck(|| $engine).unwrap();
            assert!(report.on_m > report.under_m + 5.0, "{report:?}");
        }

        #[test]
        fn a_metal_detector_finds_what_somebody_lost() {
            let report = check_detector(|| $engine).unwrap();
            assert!(report.spadefuls > 0, "{report:?}");
        }

        #[test]
        fn holes_are_dug_and_the_sea_fills_them() {
            check_dig(|| $engine).unwrap();
        }

        #[test]
        fn a_board_throws_a_player_into_the_pool() {
            let report = check_diving(|| $engine).unwrap();
            assert!(report.highest_m > 0.8 && report.points > 3.0, "{report:?}");
        }

        #[test]
        fn a_bicycle_on_hire_goes_back_to_its_dock() {
            check_dock(|| $engine).unwrap();
        }

        #[test]
        fn a_player_goes_through_the_storm_drains() {
            let report = check_drains($engine).unwrap();
            assert!(report.walked_m > 20.0, "{report:?}");
        }

        #[test]
        fn a_driver_sees_their_own_steering_at_once() {
            let report = check_drive_lead(|| $engine).unwrap();
            assert!(report.answered_after_s < report.went_after_s, "{report:?}");
        }

        #[test]
        fn a_player_is_taken_up_a_drop_tower_and_dropped() {
            let report = check_drop_tower(|| $engine).unwrap();
            println!("{report:?}");
            assert!((16.0..17.0).contains(&report.highest_m), "{report:?}");
            assert!((11.0..17.0).contains(&report.falls_m_s), "{report:?}");
        }

        #[test]
        fn things_are_held_thrown_and_fired() {
            check_equipment(|| $engine).unwrap();
        }

        #[test]
        fn tools_shots_nets_and_holds_do_what_they_should() {
            let report = check_equipment(|| $engine).unwrap();
            assert!(report.hits >= 1 && report.painted >= 1, "{report:?}");
            assert!(report.shots < 40, "{report:?}");
            assert!(report.bought_back < 0.7, "{report:?}");
        }

        #[test]
        fn an_escalator_carries_someone_who_stands_still_up_to_the_platform() {
            let report = check_escalator(|| $engine).unwrap();
            assert!((report.carried_m_s - 0.424).abs() < 0.02, "{report:?}");
            assert!(report.jolt_m < 0.1, "{report:?}");
        }

        #[test]
        fn a_player_joins_in_the_yoga() {
            let report = check_exercise($engine).unwrap();
            assert!(report.moves >= 5, "{report:?}");
        }

        #[test]
        fn whoever_is_stuck_on_a_cliff_or_out_at_sea_is_fetched() {
            let report = check_far_rescue(|| $engine).unwrap();
            assert!(report.helicopter_s > 20.0, "{report:?}");
        }

        #[test]
        fn a_player_drives_somebody_for_money() {
            let report = check_fares(|| $engine).unwrap();
            assert!(report.paid_cents >= 310, "{report:?}");
        }

        #[test]
        fn a_tree_comes_down_to_an_axe() {
            let report = check_felling($engine).unwrap();
            assert!(report.blows >= 3, "{report:?}");
        }

        #[test]
        fn a_car_goes_through_a_fence() {
            let report = check_fence(|| $engine).unwrap();
            assert!(report.went_on_at_m_s > 1.0, "{report:?}");
        }

        #[test]
        fn a_fence_is_cut_and_mended_by_hand() {
            check_fence_by_hand(|| $engine).unwrap();
        }

        #[test]
        fn a_car_left_behind_is_brought_by_phone() {
            let report = check_fetch(|| $engine).unwrap();
            assert_eq!(report.cost_cents, 1_200, "{report:?}");
        }

        #[test]
        fn a_player_is_in_a_film_for_pay() {
            let report = check_film(|| $engine).unwrap();
            assert_eq!(report.paid_cents, 5_000, "{report:?}");
        }

        #[test]
        fn two_players_share_a_tent_a_purse_and_a_question() {
            let report = check_finds_together(|| $engine).unwrap();
            assert!(report.lay_apart_m > 0.4, "{report:?}");
            assert!(report.purse_cents > 0 && report.picked > 0, "{report:?}");
        }

        #[test]
        fn a_grove_burns_on_a_dry_wind_and_a_storm_puts_a_fire_out() {
            let report = check_fire(|| $engine).unwrap();
            assert!(
                report.most_burning >= 5 && report.burnt_out >= 1,
                "{report:?}"
            );
            assert!(report.health_lost > 0.05, "{report:?}");
        }

        #[test]
        fn an_angler_casts_lands_loses_and_reels_in() {
            let report = check_fishing(|| $engine).unwrap();
            assert_eq!((report.casts, report.missed), (3, 1), "{report:?}");
            assert!(
                report.depth_m >= 0.5 && report.length_cm >= 15.0,
                "{report:?}"
            );
        }

        #[test]
        fn hair_is_cut_and_clothes_are_tried_on() {
            let report = check_fitting(|| $engine).unwrap();
            assert!(report.cut_cents > report.top_cents, "{report:?}");
        }

        #[test]
        fn a_garage_opens_and_holds_until_it_does() {
            let report = check_fixtures(|| $engine).unwrap();
            println!("{report:?}");
        }

        #[test]
        fn flats_on_upper_floors_are_reached_by_stairs_and_lift() {
            let report = check_flats(|| $engine).unwrap();
            assert!(report.climbed_m > 2.5 && report.rode_m > 6.0, "{report:?}");
            assert!(report.came_to_roof, "{report:?}");
        }

        #[test]
        fn two_players_ride_one_lift_to_floors_of_their_own() {
            let report = check_flats_together(|| $engine).unwrap();
            assert!(report.let_out_s > 3.5, "{report:?}");
            assert!(report.back_within_m < 2.0, "{report:?}");
        }

        #[test]
        fn flowers_are_picked_before_a_house_and_given_away() {
            let report = check_flowers($engine).unwrap();
            assert_eq!((report.picked, report.given), (2, 1), "{report:?}");
        }

        #[test]
        fn officers_follow_a_player_up_the_stairs_and_look_for_them_there() {
            let report = check_followed_in(|| $engine).unwrap();
            assert!(report.storeys_looked >= 3, "{report:?}");
            assert!(report.on_roof_m < 40.0 && report.lost_s > 5.0, "{report:?}");
        }

        #[test]
        fn friends_come_by_invitation_and_find_each_other() {
            let physics = || -> Engine { $engine };
            let report = check_friends(physics).unwrap();
            assert!(
                report.started_within_m < 12.0 && report.cab_within_m < 12.0,
                "{report:?}"
            );
        }

        #[test]
        fn friends_share_things_orders_and_trouble() {
            let physics = || -> Engine { $engine };
            let report = check_friends_share(physics).unwrap();
            assert!(report.orders >= 3, "{report:?}");
        }

        #[test]
        fn a_car_runs_dry_and_goes_better_with_better_parts() {
            check_garage(|| $engine).unwrap();
        }

        #[test]
        fn a_wall_breaks_and_a_guard_rail_holds() {
            let report = check_garden_wall(|| $engine).unwrap();
            assert!(report.down >= 1, "{report:?}");
        }

        #[test]
        fn gas_leaks_burns_and_is_shut_off() {
            check_gas(|| $engine).unwrap();
        }

        #[test]
        fn the_jetpack_motorcycle_grappling_line_and_boat_work() {
            let report = check_gear($engine).unwrap();
            assert!(report.fuel_used > 0.0, "{report:?}");
            // The house has a wall for the line to hook.
            assert!(
                report.grapple_lift_m.is_some_and(|lift_m| lift_m > 0.5),
                "{report:?}"
            );
        }

        #[test]
        fn a_player_plays_a_hole_of_golf() {
            let report = check_golf(|| $engine).unwrap();
            assert!((1..=8).contains(&report.strokes), "{report:?}");
        }

        #[test]
        fn goods_are_taken_paid_for_stolen_and_broken() {
            let report = check_goods(|| $engine).unwrap();
            assert!(
                report.paid_cents > 0 && report.hall.toppled > 0,
                "{report:?}"
            );
        }

        #[test]
        fn sand_is_dug_sooner_than_clay_and_rock_stops_a_spade() {
            let report = check_ground_below(|| $engine).unwrap();
            assert!(report.sand > report.clay, "{report:?}");
        }

        #[test]
        fn families_and_visitors_keep_together() {
            let report = check_groups(|| $engine).unwrap();
            assert!(report.visitors >= 5 && report.told >= 1, "{report:?}");
        }

        #[test]
        fn a_clinic_and_a_restaurant_are_walked_into_and_used() {
            let report = check_halls(|| $engine).unwrap();
            assert!(report.sitting > 0 && report.paid_cents > 0, "{report:?}");
        }

        #[test]
        fn a_player_walks_and_drives_between_two_servers() {
            let report = check_handover(|| $engine).unwrap();
            assert_eq!(report.handovers, 4, "{report:?}");
            assert_eq!(report.driven_handovers, 2, "{report:?}");
            assert!(report.speed_kept > 0.8, "{report:?}");
            assert!(report.clocks_apart_s < 2.0, "{report:?}");
            assert_eq!(report.ridden_handovers, 1, "{report:?}");
            assert!(report.ridden_speed_kept > 0.8, "{report:?}");
            assert_eq!(report.flown_handovers, 1, "{report:?}");
            assert!(report.flown_speed_kept > 0.8, "{report:?}");
            assert!(report.flown_above_m > 40.0, "{report:?}");
        }

        #[test]
        fn loose_things_are_lifted_thrown_and_towed() {
            let report = check_haul($engine).unwrap().unwrap();
            assert!(report.threw_m > 4.0 && report.towed_m > 20.0, "{report:?}");
        }

        #[test]
        fn sea_lions_leave_the_beach_to_whoever_walks_up() {
            let report = check_haulout(|| $engine).unwrap();
            assert!(report.came_within_m > 8.0, "{report:?}");
        }

        #[test]
        fn a_heavy_helicopter_carries_a_car_through_the_air() {
            let report = check_heavy_helicopter(|| $engine).unwrap();
            let (high_m, far_m) = report.carried.unwrap();
            assert!(high_m > 15.0 && far_m > 100.0, "{report:?}");
        }

        #[test]
        fn an_officer_holds_a_player() {
            let report = check_held($engine).unwrap();
            assert!(report.got_m < 0.6, "{report:?}");
        }

        #[test]
        fn a_helicopter_flies_lands_and_breaks_its_rotor_on_a_wall() {
            let report = check_helicopter(|| $engine).unwrap();
            assert!(
                report.pilot_hurt.is_some_and(|hurt| hurt > 0.0),
                "{report:?}"
            );
        }

        #[test]
        fn a_player_climbs_outdoor_steps_to_a_courtyard_and_walks_under_a_house_on_stilts() {
            let report = check_hillside(|| $engine).unwrap();
            assert!((4.0..6.0).contains(&report.climbed_m), "{report:?}");
            assert!(report.climbed_s < 15.0, "{report:?}");
        }

        #[test]
        fn a_car_pulls_a_trailer_and_a_truck_lifts_a_car() {
            let report = check_hitch(|| $engine).unwrap();
            eprintln!("{report:?}");
        }

        #[test]
        fn a_house_is_bought_used_and_sold() {
            check_home(|| $engine).unwrap();
        }

        #[test]
        fn a_horse_walks_trots_gallops_and_stops() {
            check_horse(|| $engine).unwrap();
        }

        #[test]
        fn the_badly_hurt_are_fetched_and_are_well_again() {
            let report = check_hurt(|| $engine).unwrap();
            assert!(report.lay_s > 5.0 && report.bill_cents > 0, "{report:?}");
        }

        #[test]
        fn water_shoots_out_of_a_hydrant_a_car_knocks_off() {
            let report = check_hydrant(|| $engine).unwrap();
            assert!(report.thrown >= 1 && report.ran_s > 5.0, "{report:?}");
        }

        #[test]
        fn an_ice_cream_truck_stops_for_who_waits() {
            let report = check_ice_cream(|| $engine).unwrap();
            assert!(report.sold == 1, "{report:?}");
        }

        #[test]
        fn a_house_on_a_hillside_is_gone_through() {
            let report = check_indoors(|| $engine).unwrap();
            assert!(report.climbed_m > 2.0, "{report:?}");
        }

        #[test]
        fn anything_in_play_is_looked_at_and_changed() {
            let report = check_inspect(|| $engine).unwrap();
            assert!(
                report.seen.len() >= 5 && report.refused.contains("moderator"),
                "{report:?}"
            );
        }

        #[test]
        fn a_jet_takes_off_and_lands_on_its_wheels_and_on_its_belly() {
            let report = check_jet(|| $engine).unwrap();
            assert!((30.0..800.0).contains(&report.slid_m), "{report:?}");
        }

        #[test]
        fn a_jet_ski_turns_by_its_jet() {
            let report = check_jet_ski($engine).unwrap();
            assert!(report.speed_m_s > 15.0, "{report:?}");
        }

        #[test]
        fn a_player_does_everyday_jobs_and_owns_a_shop() {
            let report = check_jobs(|| $engine).unwrap();
            assert!(report.orders >= 2, "{report:?}");
        }

        #[test]
        fn a_pilot_jumps_glides_parachutes_into_the_sea_and_dives() {
            let report = check_jump($engine).unwrap();
            assert!(report.jumped_from_m > 600.0, "{report:?}");
            assert!(report.health > 0.99, "{report:?}");
        }

        #[test]
        fn traffic_minds_the_junctions() {
            let report = check_junctions(|| $engine).unwrap();
            assert!(report.crossed > 0, "{report:?}");
        }

        #[test]
        fn a_parked_car_is_shoved_by_one_and_another_is_driven_off() {
            let report = check_kerb(|| $engine).unwrap();
            assert!(report.hit_at_m_s > 1.0, "{report:?}");
        }

        #[test]
        fn someone_struck_by_a_car_goes_down_and_gets_up() {
            let report = check_knock(|| $engine).unwrap();
            assert!(
                report.knocked >= 1 && report.most_fleeing >= 1,
                "{report:?}"
            );
            assert_eq!(report.knocked_with_conflict_off, 0, "{report:?}");
            assert_eq!(
                report.people_before_and_after.0, report.people_before_and_after.1,
                "{report:?}"
            );
            assert!(report.thrown_m > 1.0, "{report:?}");
            assert!(
                report.fall_health_left > 0.0 && report.fall_health_left < 1.0,
                "{report:?}"
            );
        }

        #[test]
        fn a_ladder_leads_down_a_pier_to_the_sea_and_up_again() {
            let report = check_ladder(|| $engine).unwrap();
            assert!(report.up_s > 8.0 && report.down_s > 8.0, "{report:?}");
        }

        #[test]
        fn a_fire_crew_fetches_people_from_a_roof_and_a_window_by_ladder() {
            let report = check_ladder_rescue(|| $engine).unwrap();
            assert!(report.player_s.is_some(), "{report:?}");
        }

        #[test]
        fn a_car_brings_a_street_light_down() {
            let report = check_lamp(|| $engine).unwrap();
            assert!(report.went_on_at_m_s > 1.0, "{report:?}");
        }

        #[test]
        fn a_shot_puts_a_street_lamp_out() {
            check_lamp_shot(|| $engine).unwrap();
        }

        #[test]
        fn a_landmark_stands_in_place_of_the_block_and_is_solid() {
            let report = check_landmark(|| $engine).unwrap();
            assert!(report.held_off_m.is_some(), "{report:?}");
        }

        #[test]
        fn a_player_runs_two_laps_among_others() {
            let report = check_laps(|| $engine).unwrap();
            assert!(report.runners > 0, "{report:?}");
        }

        #[test]
        fn a_large_building_comes_down_a_wing_at_a_time() {
            let report = check_large_collapse(|| $engine).unwrap();
            println!("{report:?}");
        }

        #[test]
        fn large_things_are_as_solid_as_they_look() {
            let report = check_large_things(|| $engine).unwrap();
            assert!(
                report.stood_m > 0.5 && report.blows > 1 && report.car_came_m > 1.0,
                "{report:?}"
            );
        }

        #[test]
        fn a_world_goes_on_when_its_server_is_started_again() {
            let physics = || -> Engine { $engine };
            let report = check_lasting(physics).unwrap();
            assert!(report.dog_within_m < 6.0, "{report:?}");
        }

        #[test]
        fn pushing_people_brings_a_warning_an_officer_and_a_penalty() {
            let report = check_law(|| $engine).unwrap();
            assert!(report.pushes_until_sought >= 2, "{report:?}");
            assert!(report.officer_set_out_m > 40.0, "{report:?}");
            assert!(report.officer_arrival_s > 5.0, "{report:?}");
            assert!(report.penalty_cents >= 20_000, "{report:?}");
            assert_eq!(report.searches_with_law_off, 0, "{report:?}");
            assert_eq!(report.lost, 1, "{report:?}");
        }

        #[test]
        fn whoever_leaves_in_the_middle_of_work_can_go_on_with_it() {
            let report = check_left_at_work(|| $engine).unwrap();
            assert!(report.lifted && report.boxes > 0, "{report:?}");
        }

        #[test]
        fn whoever_turns_left_has_a_lane_and_an_arrow_for_it() {
            let report = check_left_lanes(|| $engine).unwrap();
            println!("{report:?}");
        }

        #[test]
        fn a_lift_goes_to_the_roof_of_a_tower_and_back() {
            let report = check_lift(|| $engine).unwrap();
            assert!(report.stood, "{report:?}");
        }

        #[test]
        fn balloons_lift_a_car_and_a_thruster_pushes_it() {
            let report = check_lifters(|| $engine).unwrap().unwrap();
            assert!(report.lifted_m > 5.0 && report.pushed_m > 5.0, "{report:?}");
        }

        #[test]
        fn a_line_from_a_launcher_winds_a_car_in() {
            let report = check_lines($engine).unwrap().unwrap();
            assert!(report.came_m > 4.0, "{report:?}");
        }

        #[test]
        fn what_is_not_theirs_is_taken_back_from_bag_and_boot() {
            use check_look_through;
            let report = check_look_through($engine).unwrap();
            assert!(report.penalty_cents > 18_000, "{report:?}");
        }

        #[test]
        fn someone_who_keeps_low_slides_goes_under_things_hangs_and_rolls() {
            let report = check_low(|| $engine).unwrap();
            assert!((1.8..2.4).contains(&report.hung_m), "{report:?}");
            assert!(report.health.0 > report.health.1, "{report:?}");
        }

        #[test]
        fn townspeople_work_a_crane_and_a_forklift() {
            let report = check_machine_workers($engine).unwrap();
            assert!(report.crane_m > 7.0, "{report:?}");
            assert!(report.moved_m > 2.5, "{report:?}");
            assert!(
                report.lifted >= 3 && report.lifted - report.set_down <= 1,
                "{report:?}"
            );
        }

        #[test]
        fn two_players_lift_carry_and_dig_with_machines() {
            let report = check_machines($engine).unwrap();
            let (high_m, far_m) = report.bricks.unwrap();
            assert!(high_m > 0.8 && far_m > 8.0, "{report:?}");
            assert!(report.wandered_m.unwrap() < 0.25, "{report:?}");
            let (high_m, far_m) = report.pipes.unwrap();
            assert!(high_m > 1.0 && far_m > 2.0, "{report:?}");
        }

        #[test]
        fn mail_is_brought_from_house_to_house() {
            let report = check_mail(|| $engine).unwrap();
            assert!(report.houses >= 2, "{report:?}");
        }

        #[test]
        fn drivers_turn_right_on_red() {
            let report = check_manners(|| $engine).unwrap();
            assert!(report.right_on_red > 0, "{report:?}");
        }

        #[test]
        fn a_street_market_is_held_and_sells() {
            check_market(|| $engine).unwrap();
        }

        #[test]
        fn an_ambulance_comes_to_someone_taken_ill() {
            let report = check_medics(|| $engine).unwrap();
            assert!(report.at_the_side >= 1, "{report:?}");
        }

        #[test]
        fn parking_at_a_meter_is_paid_for() {
            let report = check_meters(|| $engine).unwrap();
            assert_eq!(report.left_cents, [6_500, 9_800], "{report:?}");
        }

        #[test]
        fn every_kind_of_goal_is_done() {
            use $crate::play::check::{MISSION_DEEDS, check_mission_deeds};
            std::thread::scope(|threads| {
                for ending in MISSION_DEEDS {
                    threads.spawn(move || {
                        check_mission_deeds(|| $engine, ending).expect(ending);
                    });
                }
            });
        }

        #[test]
        fn somebody_is_brought_home_or_is_frightened_away() {
            for ending in MISSION_ESCORT {
                check_mission_escort(|| $engine, ending).expect(ending);
            }
        }

        #[test]
        fn eight_see_to_an_emergency_together() {
            let physics = || -> Engine { $engine };
            let report = check_mission_for_eight(physics).unwrap();
            assert!(report.tasks >= 8, "{report:?}");
        }

        #[test]
        fn friends_do_a_mission_together() {
            let physics = || -> Engine { $engine };
            let report = check_mission_together(physics).unwrap();
            assert_eq!(report.paid_cents, [2_000; 2], "{report:?}");
        }

        #[test]
        fn a_mission_goes_wrong_is_kept_and_ends_as_the_player_decides() {
            check_missions(|| $engine).unwrap();
        }

        #[test]
        fn a_world_is_made_the_moon_and_what_is_loose_floats_in_its_sea() {
            let report = check_nature(|| $engine).unwrap();
            println!("{report:?}");
            let afloat = report.afloat.unwrap();
            assert!(afloat.things >= 5, "{report:?}");
        }

        #[test]
        fn two_share_what_burns_falls_and_runs_over() {
            let report = check_newest_together(|| $engine).unwrap();
            assert!(report.rode_down_m.is_some_and(|m| m > 1.0), "{report:?}");
        }

        #[test]
        fn days_that_are_not_like_others_are_kept() {
            let report = check_occasions(|| $engine).unwrap();
            assert!(report.reward_cents > 0, "{report:?}");
        }

        #[test]
        fn a_car_finds_earth_and_sand_harder_than_a_road() {
            let report = check_off_road(|| $engine).unwrap();
            assert!(report.sand.speed_m_s > 4.0, "{report:?}");
        }

        #[test]
        fn people_stop_and_film_a_fire() {
            let report = check_onlookers(|| $engine).unwrap();
            assert!(report.most >= 2 && report.filming >= 1, "{report:?}");
        }

        #[test]
        fn oranges_are_picked_in_winter_and_run_out() {
            let report = check_orchard(|| $engine).unwrap();
            assert_eq!(report.picked.picked, 3, "{report:?}");
        }

        #[test]
        fn order_is_kept_among_strangers() {
            let report = check_order(|| $engine).unwrap();
            assert!(report.lost_share > report.lost_safe_share, "{report:?}");
        }

        #[test]
        fn a_paddleboard_is_paddled_and_turned() {
            let report = check_paddleboard($engine).unwrap();
            assert!(report.speed_m_s > 1.0, "{report:?}");
        }

        #[test]
        fn drivers_park_at_the_kerb_and_drive_off() {
            let report = check_parking(|| $engine).unwrap();
            assert!(report.parked > 0 && report.left > 0, "{report:?}");
        }

        #[test]
        fn vehicles_lose_parts_and_go_without_them_until_they_are_mended() {
            let report = check_parts(|| $engine).unwrap();
            assert!(report.off_cars >= 2, "{report:?}");
            assert!(
                report.off_motorcycle.is_some_and(|off| off >= 1),
                "{report:?}"
            );
        }

        #[test]
        fn drivers_pass_someone_slow_when_nobody_comes() {
            let report = check_pass($engine).unwrap();
            assert!(report.passed >= 1, "{report:?}");
        }

        #[test]
        fn a_friend_rides_along() {
            let physics = || -> Engine { $engine };
            let report = check_passengers(physics).unwrap();
            assert!(report.driven_m > 25.0, "{report:?}");
        }

        #[test]
        fn police_on_patrol_stop_who_drives_over_a_red_light_or_too_fast() {
            let report = check_patrol(|| $engine).unwrap();
            println!("{report:?}");
            assert!(report.red_light_cents > report.too_fast_cents, "{report:?}");
        }

        #[test]
        fn the_dog_follows_sits_stays_waits_rides_and_cowers() {
            let report = check_pet($engine).unwrap();
            assert!(report.followed_m > 30.0, "{report:?}");
            assert!(report.moved_while_staying_m < 0.01, "{report:?}");
            assert!(report.deepest_water_m < 0.36, "{report:?}");
            assert!(report.rode_m > 20.0, "{report:?}");
        }

        #[test]
        fn many_pets_come_along_are_seen_to_and_are_kept() {
            let report = check_pets(&|| $engine).unwrap();
            assert_eq!((report.walked, report.kept), (5, 4), "{report:?}");
        }

        #[test]
        fn a_phone_tells_the_weather_and_calls_a_cab() {
            let report = check_phone(|| $engine).unwrap();
            assert!(report.fare_cents > 310, "{report:?}");
        }

        #[test]
        fn a_jet_ski_breaks_a_weak_pile_and_not_a_strong_one() {
            let report = check_pile(|| $engine).unwrap();
            println!("{report:?}");
        }

        #[test]
        fn a_player_walks_drives_swims_and_is_stopped_by_a_wall() {
            let report = check_play($engine).unwrap();
            assert!(report.drove_m > 30.0 && report.swam_m > 3.0, "{report:?}");
            // The walker is stopped by the wall of the house, about the width
            // of their own body short of it.
            assert!(
                report
                    .wall_gap_m
                    .is_some_and(|gap_m| (0.0..1.0).contains(&gap_m)),
                "{report:?}"
            );
        }

        #[test]
        fn a_playground_is_played_on() {
            let report = check_playground(|| $engine).unwrap();
            assert!(report.slid_s > 0.5, "{report:?}");
        }

        #[test]
        fn whoever_falls_into_a_pool_swims_and_climbs_out() {
            let report = check_pool(|| $engine).unwrap();
            assert!(report.climbed_out, "{report:?}");
        }

        #[test]
        fn players_walk_and_talk_over_poor_lines() {
            let reports = check_poor_lines(|| $engine).unwrap();
            assert_eq!(reports.len(), 4, "{reports:?}");
        }

        #[test]
        fn a_car_brings_down_a_power_pole() {
            check_power_pole(|| $engine).unwrap();
        }

        #[test]
        fn nothing_counts_where_a_player_practises() {
            use check_practice;
            let report = check_practice($engine).unwrap();
            assert!(report.back_within_m < 3.0, "{report:?}");
        }

        #[test]
        fn a_police_car_comes_after_a_player_who_drives() {
            let report = check_pursuit(|| $engine).unwrap();
            assert!(report.took_s > 5.0, "{report:?}");
        }

        #[test]
        fn an_earthquake_throws_people_down_and_brings_walls_down() {
            let report = check_quake(|| $engine).unwrap();
            assert!(report.great_peak_m_s > 2.0, "{report:?}");
            assert_eq!(
                report.buildings_shaken_and_damaged.0, report.buildings_shaken_and_damaged.1,
                "{report:?}"
            );
            assert!(report.sections_saved >= 2, "{report:?}");
            assert!(
                report.people_fell >= 1 && report.moderate_ran >= 1,
                "{report:?}"
            );
        }

        #[test]
        fn one_quarter_is_without_power_and_the_next_is_not() {
            let report = check_quarters(|| $engine).unwrap();
            assert!(report.paid_cents > 0, "{report:?}");
        }

        #[test]
        fn a_player_runs_a_race() {
            let report = check_race(|| $engine).unwrap();
            assert!(report.racing >= 5 && report.jogging >= 1, "{report:?}");
        }

        #[test]
        fn someone_knocked_down_falls_limb_by_limb() {
            let report = check_ragdoll(|| $engine).unwrap();
            assert!(report.limp, "{report:?}");
            assert!(report.neck_most_m > 0.1, "{report:?}");
            assert!(report.thrown_m > 1.0, "{report:?}");
        }

        #[test]
        fn a_train_is_ridden_and_driven() {
            let report = check_railway($engine).unwrap();
            assert!(report.rode_m > 300.0 && report.drove_m > 90.0, "{report:?}");
        }

        #[test]
        fn houses_are_taken_down_and_built_anew() {
            check_rebuilding(|| $engine).unwrap();
        }

        #[test]
        fn people_drink_at_a_fountain_and_buy_from_a_machine() {
            let report = check_refresh($engine).unwrap();
            assert!(report.refreshed > report.winded, "{report:?}");
        }

        #[test]
        fn low_drivers_fill_up_and_charge_on_this_physics() {
            let report = check_refuel(|| $engine).unwrap();
            assert!(report.nearest_pump_m > 1.5, "{report:?}");
        }

        #[test]
        fn whoever_loses_the_connection_comes_back_by_themselves() {
            let report = check_rejoin(|| $engine).unwrap();
            assert!(report.silent_for_s < 5.0, "{report:?}");
        }

        #[test]
        fn swimmers_in_trouble_are_brought_in() {
            let report = check_rescue(|| $engine).unwrap();
            assert!(report.lifeguard_s > 20.0, "{report:?}");
        }

        #[test]
        fn players_bring_others_in_with_a_boat_and_a_helicopter() {
            check_rescuers(|| $engine).unwrap();
        }

        #[test]
        fn friends_share_a_ladder_a_race_a_side_and_a_quarrel() {
            let report = check_rescues_together(|| $engine).unwrap();
            println!("{report:?}");
        }

        #[test]
        fn a_push_lands_on_whom_the_pusher_saw() {
            let report = check_rewind(|| $engine).unwrap();
            assert!(report.landed > 0, "{report:?}");
        }

        #[test]
        fn riders_in_traffic_fall_off_and_ride_on() {
            let report = check_riders(|| $engine).unwrap();
            assert!(report.most.0 >= 1 && report.most.1 >= 2, "{report:?}");
            assert!(report.off_s > 4.0, "{report:?}");
        }

        #[test]
        fn whoever_leaves_on_a_ride_comes_back_beside_it() {
            let report = check_rides_together(|| $engine).unwrap();
            assert!(report.sat_apart_m > 0.7, "{report:?}");
            assert!(report.off_track_m > 1.6, "{report:?}");
        }

        #[test]
        fn a_rip_current_pulls_out_and_is_left_sideways() {
            check_rip(|| $engine).unwrap();
        }

        #[test]
        fn a_player_helps_at_the_roadside_on_this_physics() {
            let report = check_roadside(|| $engine).unwrap();
            assert!(report.for_wheel_cents > 2_500, "{report:?}");
        }

        #[test]
        fn a_crew_with_ropes_brings_people_up_a_cliff() {
            check_rope_crew(|| $engine).unwrap();
        }

        #[test]
        fn a_street_falls_to_its_gutter_and_has_a_hole() {
            let report = check_rough_street(|| $engine).unwrap();
            assert!(report.traffic.0 >= 2, "{report:?}");
        }

        #[test]
        fn a_driver_goes_round_someone_standing_in_the_road() {
            let report = check_round($engine).unwrap();
            assert!(report.rounded >= 1, "{report:?}");
            assert!(report.nearest_m >= 1.5, "{report:?}");
            assert!(report.moved_m <= 0.3, "{report:?}");
            assert!(report.parked_rounded >= 3, "{report:?}");
            assert!(report.parked_waited < report.parked_rounded, "{report:?}");
        }

        #[test]
        fn traffic_goes_round_a_roundabout() {
            let report = check_roundabout($engine, 18.0).unwrap();
            assert!(report.gave_way >= 2, "{report:?}");
        }

        #[test]
        fn a_dinghy_sails_by_the_wind() {
            let report = check_sail($engine).unwrap();
            assert!(report.across_m_s > report.in_irons_m_s, "{report:?}");
        }

        #[test]
        fn a_sandcastle_is_built_trodden_down_and_taken_by_the_sea() {
            let report = check_sandcastle(|| $engine).unwrap();
            assert_eq!(report.castles.finished, 1, "{report:?}");
        }

        #[test]
        fn crews_close_places_off() {
            let report = check_scenes(|| $engine).unwrap();
            assert!(report.police_lengths >= 5, "{report:?}");
        }

        #[test]
        fn a_scooter_is_hired_by_the_minute() {
            check_scooter(|| $engine).unwrap();
        }

        #[test]
        fn a_seaplane_takes_off_from_the_sea_and_lands_on_it() {
            let report = check_seaplane($engine).unwrap();
            assert!(report.landed_at_m_s > 10.0, "{report:?}");
        }

        #[test]
        fn the_police_look_where_they_saw_somebody_and_more_of_them_come() {
            let report = check_search(|| $engine).unwrap();
            // Behind a house nobody sees the player until they have come round it.
            assert!(report.hidden_s > 2.0, "{report:?}");
            assert_eq!(report.most_officers, 3, "{report:?}");
        }

        #[test]
        fn players_join_talk_leave_and_come_back() {
            let report = check_session(|| $engine).unwrap();
            assert_eq!(report.second_name, "Ada 2", "{report:?}");
            assert!(report.back_within_m < 1.0, "{report:?}");
        }

        #[test]
        fn a_player_clears_a_blocked_sewer() {
            let report = check_sewers($engine).unwrap();
            assert!(report.rats > 0, "{report:?}");
        }

        #[test]
        fn two_servers_share_one_street() {
            let report = check_shared(|| $engine).unwrap();
            assert!(report.crossings >= 1, "{report:?}");
            assert!(report.car_apart_m < 5.0, "{report:?}");
        }

        #[test]
        fn a_motorcycle_shoves_a_crate_aside_and_rides_on() {
            let report = check_shove($engine).unwrap();
            assert!(report.shoved >= 1, "{report:?}");
            assert!(report.health > 0.99, "{report:?}");
        }

        #[test]
        fn a_shop_shuts_for_the_night() {
            let report = check_shutters(|| $engine).unwrap();
            assert!(report.stopped_m > 0.0, "{report:?}");
        }

        #[test]
        fn a_skateboard_is_ridden_and_carried() {
            check_skateboard(|| $engine).unwrap();
        }

        #[test]
        fn a_skunk_sprays_who_comes_too_near() {
            let report = check_skunks(|| $engine).unwrap();
            assert!((0.3..3.0).contains(&report.sprayed_at_m), "{report:?}");
        }

        #[test]
        fn a_bank_comes_down_after_days_of_rain() {
            let report = check_slide(|| $engine).unwrap();
            assert!(report.on_the_road >= 2, "{report:?}");
        }

        #[test]
        fn a_rattlesnake_warns_before_it_bites() {
            let report = check_snakes(|| $engine).unwrap();
            assert!(report.warned_at_m > 2.0, "{report:?}");
            assert!(report.health_left > 0.5, "{report:?}");
        }

        #[test]
        fn a_walker_comes_up_against_people() {
            let report = check_solid(|| $engine).unwrap();
            assert!(report.nearest_m > 0.5, "{report:?}");
            assert!(report.nearest_through_m < 0.3, "{report:?}");
        }

        #[test]
        fn a_player_hears_what_happens() {
            let report = check_sound($engine).unwrap();
            assert!(report.told >= 3, "{report:?}");
        }

        #[test]
        fn spikes_let_a_cars_tyres_down() {
            let report = check_spikes(|| $engine).unwrap();
            assert!(report.mended_m_s > report.flat_m_s, "{report:?}");
        }

        #[test]
        fn traffic_goes_on_slowly_over_spikes() {
            check_spikes_in_traffic(|| $engine).unwrap();
        }

        #[test]
        fn a_player_plays_tennis_and_shoots_hoops() {
            let report = check_sport(|| $engine).unwrap();
            assert!(report.struck.0 > report.struck.1, "{report:?}");
        }

        #[test]
        fn a_roof_carries_whoever_stands_on_it() {
            check_stands(|| $engine).unwrap();
        }

        #[test]
        fn an_ambulance_leaves_its_bay_and_backs_in_again() {
            let report = check_station_bays($engine).unwrap();
            eprintln!("{report:?}");
            assert!(report.home_s > 10.0, "{report:?}");
        }

        #[test]
        fn an_ambulance_sets_out_from_its_station() {
            check_stations($engine).unwrap();
        }

        #[test]
        fn two_share_a_story_a_shop_and_a_burning_boat() {
            let report = check_story_shops_together(|| $engine).unwrap();
            assert!(report.paid_cents > 0, "{report:?}");
            assert_eq!(report.been_through.len(), 2, "{report:?}");
        }

        #[test]
        fn bars_fill_goods_arrive_and_people_quarrel() {
            check_street_life(|| $engine).unwrap();
        }

        #[test]
        fn a_street_is_closed_for_a_race_and_a_player_runs_it() {
            let report = check_street_race(|| $engine).unwrap();
            assert!(report.runners >= 10 && report.barriers >= 1, "{report:?}");
        }

        #[test]
        fn a_car_on_the_pavement_knocks_things_down() {
            let down = check_street_things(|| $engine).unwrap();
            assert!(down >= 2, "{down}");
        }

        #[test]
        fn trouble_in_the_streets_comes_and_goes() {
            let report = check_street_trouble(|| $engine).unwrap();
            assert!(report.let_go >= 4 && report.chasing >= 1, "{report:?}");
        }

        #[test]
        fn blows_are_answered_blocked_and_mended() {
            let report = check_strike(|| $engine).unwrap();
            assert!(report.landed >= 3 && report.blocked >= 1, "{report:?}");
            assert!(report.health_left > 0.0, "{report:?}");
            assert_eq!(report.landed_when_off, 0, "{report:?}");
        }

        #[test]
        fn a_wing_that_falls_strikes_the_building_beside_it() {
            check_struck_neighbour(|| $engine).unwrap();
        }

        #[test]
        fn whoever_is_stuck_gets_out_by_phone() {
            let report = check_stuck(|| $engine).unwrap();
            assert!(report.in_car_m.is_some(), "{report:?}");
        }

        #[test]
        fn whoever_rings_in_a_stuck_lift_is_helped() {
            check_stuck_lift(|| $engine).unwrap();
        }

        #[test]
        fn stunts_are_measured_and_kept() {
            check_stunts(|| $engine).unwrap();
        }

        #[test]
        fn the_submersible_dives_rests_on_the_floor_and_comes_up() {
            let report = check_sub($engine).unwrap();
            assert!(report.deepest_m > 4.0, "{report:?}");
            assert!(report.least_clearance_m > 0.1, "{report:?}");
            assert!(report.speed_m_s > 1.2, "{report:?}");
        }

        #[test]
        fn a_surfer_catches_a_wave_and_rides_it_in() {
            let report = check_surf(|| $engine).unwrap();
            assert!(report.ride_m > report.came_off_after_m, "{report:?}");
            assert!(report.tallest_face_m > 0.5, "{report:?}");
        }

        #[test]
        fn a_storm_surge_floats_someone_off_the_beach() {
            let report = check_surge(|| $engine).unwrap();
            assert!(
                report.afloat_for_s > 6.0 && report.people_ran >= 1,
                "{report:?}"
            );
            assert!(report.moved_m < 2.0, "{report:?}");
        }

        #[test]
        fn what_nobody_planned_happens() {
            let report = check_surprises(|| $engine).unwrap();
            assert!(report.down_m > 1.2, "{report:?}");
        }

        #[test]
        fn a_swimmer_sees_their_own_stroke_at_once() {
            let report = check_swim_lead(|| $engine).unwrap();
            assert!(report.swum_m > 0.0, "{report:?}");
        }

        #[test]
        fn whoever_lies_in_a_street_has_tape_put_round_them() {
            let lengths = check_tape($engine).unwrap();
            println!("{lengths} lengths of tape");
        }

        #[test]
        fn a_thief_is_caught_and_the_bag_brought_back() {
            let report = check_theft(|| $engine).unwrap();
            assert!(report.reward_cents > 0, "{report:?}");
        }

        #[test]
        fn wild_trees_stop_people_and_scrub_slows_them() {
            let report = check_thicket(|| $engine).unwrap();
            assert!(report.trees_and_scrub.0 >= 1, "{report:?}");
        }

        #[test]
        fn the_tide_leaves_a_swimmer_on_the_sand_and_lowers_the_boat() {
            let report = check_tide(|| $engine).unwrap();
            assert!(report.boat_fell_m > 2.0, "{report:?}");
            assert!(
                report.dock_fell_m.is_some_and(|fell_m| fell_m > 2.0),
                "{report:?}"
            );
        }

        #[test]
        fn eight_players_share_a_session_over_a_poor_link() {
            let report = check_together(|| $engine).unwrap();
            assert_eq!(report.players, 8, "{report:?}");
            assert!(report.bytes_per_second < 64_000.0, "{report:?}");
            assert!(report.largest_step_m < 0.5, "{report:?}");
        }

        #[test]
        fn a_car_tows_another() {
            check_tow(|| $engine).unwrap();
        }

        #[test]
        fn a_tow_truck_brings_a_broken_car_in_on_this_physics() {
            let report = check_tow_in(|| $engine).unwrap();
            assert!(report.paid_cents >= 6_000, "{report:?}");
        }

        #[test]
        fn a_player_asks_the_way_walks_into_a_shop_and_buys_water() {
            let report = check_town(|| $engine).unwrap();
            // Through the doorway and over the shop's floor, not through a wall.
            assert!(report.inside_m > 1.0, "{report:?}");
            assert_eq!(
                report.money_left_cents,
                25_000 + report.earned_cents - report.paid_cents
            );
            assert!(report.stamina.1 > report.stamina.0, "{report:?}");
        }

        #[test]
        fn a_player_rides_a_roller_coaster() {
            let report = check_train(|| $engine).unwrap();
            assert!(report.highest_m > 11.0, "{report:?}");
        }

        #[test]
        fn a_tram_takes_a_player_to_the_next_stop() {
            let report = check_tram($engine).unwrap();
            assert!(report.rode_m > 200.0, "{report:?}");
        }

        #[test]
        fn a_player_drives_a_tram() {
            let (top_speed_m_s, _) = check_tram_driver($engine).unwrap();
            assert!(top_speed_m_s > 3.0, "{top_speed_m_s}");
        }

        #[test]
        fn townspeople_take_the_tram() {
            check_tram_riders($engine).unwrap();
        }

        #[test]
        fn a_player_sits_in_a_tree_and_comes_down_both_ways() {
            let report = check_treetops($engine).unwrap();
            assert!(report.sat_m > 2.0, "{report:?}");
        }

        #[test]
        fn a_food_truck_sells_and_is_solid() {
            let report = check_truck(|| $engine).unwrap();
            assert!(report.browsing > 0 && report.paid_cents > 0, "{report:?}");
        }

        #[test]
        fn a_car_drives_through_a_tunnel_and_people_walk_over_it() {
            let report = check_tunnel(|| $engine).unwrap();
            assert!(report.driven_under_m > 6.0, "{report:?}");
        }

        #[test]
        fn shops_come_and_go_and_festivals_are_held() {
            check_turnover(|| $engine).unwrap();
        }

        #[test]
        fn homes_are_visited_and_broken_into() {
            let report = check_visits(|| $engine).unwrap();
            println!("{report:?}");
        }

        #[test]
        fn players_hear_who_speaks_nearby() {
            let report = check_voice($engine).unwrap();
            assert!(report.heard_after_s < 0.6, "{report:?}");
        }

        #[test]
        fn voices_carry_over_the_edge_between_servers() {
            let report = check_voice_across(|| $engine).unwrap();
            assert!(report.heard_after_s < 0.8, "{report:?}");
        }

        #[test]
        fn a_player_joins_a_game_of_volleyball_and_plays_the_ball() {
            let report = check_volley(|| $engine).unwrap();
            assert!(report.by_player >= 3, "{report:?}");
        }

        #[test]
        fn walls_stop_a_jetpack_and_wreck_an_aeroplane() {
            let report = check_walls(|| $engine).unwrap();
            assert!(report.pilot_hurt > 0.0 && report.slid_m > 3.0, "{report:?}");
        }

        #[test]
        fn cold_water_and_hot_days_take_the_breath_away() {
            check_warmth(|| $engine).unwrap();
        }

        #[test]
        fn a_water_main_bursts_under_the_road() {
            let report = check_water_main(|| $engine).unwrap();
            assert!(report.after_quake_s >= 2.0, "{report:?}");
        }

        #[test]
        fn a_waterspout_throws_a_helicopter_about() {
            let physics = $engine;
            let thrown = check_waterspout_helicopter(physics).unwrap();
            assert!(thrown.fastest_m_s > 11.0, "{thrown:?}");
        }

        #[test]
        fn a_waterspout_throws_and_dies_on_land() {
            let report = check_waterspouts($engine).unwrap();
            assert!(report.threw_up_m > 1.5, "{report:?}");
        }

        #[test]
        fn a_boat_and_a_swimmer_ride_the_waves() {
            let report = check_waves(|| $engine).unwrap();
            assert!(report.boat_rose_m > 0.0, "{report:?}");
        }

        #[test]
        fn the_badly_hurt_choose_how_they_go_on() {
            use check_ways_on;
            check_ways_on(|| $engine).unwrap();
        }

        #[test]
        fn a_player_rides_the_big_wheel() {
            let report = check_wheel(|| $engine).unwrap();
            assert!(report.highest_m > 22.0, "{report:?}");
        }

        #[test]
        fn a_dust_devil_throws_things() {
            let report = check_whirls($engine).unwrap();
            assert!(report.threw_up_m > 0.1, "{report:?}");
        }

        #[test]
        fn a_shot_breaks_a_shop_window() {
            check_window_shot(|| $engine).unwrap();
        }

        #[test]
        fn a_windsurfing_board_goes_with_the_wind() {
            let report = check_windsurfer($engine).unwrap();
            assert!(report.across_m_s > 2.0, "{report:?}");
        }

        #[test]
        fn coins_go_into_fountains() {
            let report = check_wishes(|| $engine).unwrap();
            assert_eq!(report.wishes.sunk, 4, "{report:?}");
        }

        #[test]
        fn a_lane_is_closed_for_works_and_cars_go_by() {
            let report = check_works(|| $engine).unwrap();
            assert!(report.beside_s >= 5, "{report:?}");
        }

        #[test]
        fn a_yard_sale_sells_and_its_table_is_solid() {
            let report = check_yard_sale(|| $engine).unwrap();
            assert!(report.stopped_m > 1.2, "{report:?}");
        }

        #[test]
        fn what_waits_in_the_yards_is_taken() {
            let report = check_yards($engine).unwrap();
            eprintln!("{report:?}");
        }
    };
}
