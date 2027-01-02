//! What it costs to have something done in the buildings people walk into.

use ow_rules::rule_struct;

rule_struct! {
    /// Offices, clinics, churches and the other buildings people walk into.
    pub struct HallRules under "halls" {
        /// 1 puts people into them who work and sit there; 0 leaves them empty.
        enabled: 1.0,
        /// How near the door of one a player must be for people to be in it, in metres.
        near_m: 55.0,
        /// How many of the seats somebody sits on while it is open, as a share.
        seats_taken: 0.25,
        /// The most people who sit in one.
        most_sitting: 8.0,
        /// How near whoever works there a player must be to ask something, in metres.
        reach_m: 2.4,
        /// What a clinic takes for seeing to wounds, in dollars.
        clinic_price: 45.0,
        /// What a hotel takes for a room, in dollars.
        hotel_price: 95.0,
        /// What a gym takes for an hour, in dollars.
        gym_price: 12.0,
        /// What a candle costs in a church, in dollars.
        candle_price: 1.0,
        /// What a salon takes for a cut of hair or beard, in dollars.
        salon_price: 28.0,
        /// What it takes for dyeing hair, in dollars.
        dye_price: 55.0,
        /// What a clothes shop takes for a top, in dollars.
        top_price: 26.0,
        /// What it takes for trousers, a skirt or a dress, in dollars.
        bottom_price: 34.0,
        /// What it takes for a pair of shoes, in dollars.
        shoes_price: 48.0,
    }
}
