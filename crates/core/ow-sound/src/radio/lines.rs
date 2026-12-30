//! What the stations say between songs, in plain words and in the sounds
//! they are spoken with.

use super::speech::Voice;
use super::{OnAir, Station};

/// How each word that is said sounds. A `1` marks what is stressed.
const WORDS: &[(&str, &str)] = &[
    ("afternoon", "AE F T ER N UW1 N"),
    ("all", "AO1 L"),
    ("at", "AE T"),
    ("bay", "B EY1"),
    ("bright", "B R AY1 T"),
    ("by", "B AY"),
    ("canyon", "K AE1 N Y AX N"),
    ("clear", "K L IH1 R"),
    ("coast", "K OW1 S T"),
    ("drive", "D R AY1 V"),
    ("eight", "EY1 T"),
    ("eleven", "IH L EH1 V AX N"),
    ("evening", "IY1 V N IH NG"),
    ("five", "F AY1 V"),
    ("four", "F AO1 R"),
    ("halogen", "HH AE1 L AX JH AX N"),
    ("here", "HH IH1 R"),
    ("home", "HH OW1 M"),
    ("in", "IH N"),
    ("is", "IH Z"),
    ("it", "IH T"),
    ("lamp", "L AE1 M P"),
    ("lights", "L AY1 T S"),
    ("long", "L AO1 NG"),
    ("monica", "M AA1 N IH K AX"),
    ("more", "M AO1 R"),
    ("morning", "M AO1 R N IH NG"),
    ("music", "M Y UW1 Z IH K"),
    ("night", "N AY1 T"),
    ("nine", "N AY1 N"),
    ("ocean", "OW1 SH AX N"),
    ("on", "AA N"),
    ("one", "W AH1 N"),
    ("over", "OW1 V ER"),
    ("pier", "P IH1 R"),
    ("porchlight", "P AO1 R CH L AY T"),
    ("rain", "R EY1 N"),
    ("road", "R OW1 D"),
    ("roads", "R OW1 D Z"),
    ("room", "R UW1 M"),
    ("santa", "S AE1 N T AX"),
    ("seven", "S EH1 V AX N"),
    ("six", "S IH1 K S"),
    ("sky", "S K AY1"),
    ("slow", "S L OW1"),
    ("so", "S OW"),
    ("ten", "T EH1 N"),
    ("the", "DH AX"),
    ("this", "DH IH1 S"),
    ("three", "TH R IY1"),
    ("turn", "T ER1 N"),
    ("twelve", "T W EH1 L V"),
    ("two", "T UW1"),
    ("undertow", "AH1 N D ER T OW"),
    ("up", "AH1 P"),
    ("with", "W IH TH"),
    ("you", "Y UW"),
    // Spanish.
    ("aquí", "AA K IY1"),
    ("buen", "B W EH1 N"),
    ("cinco", "S IY1 N K OW"),
    ("con", "K OW N"),
    ("cuatro", "K W AA1 T R OW"),
    ("cuidado", "K W IY D AA1 DH OW"),
    ("de", "DH EH"),
    ("despacio", "D EH S P AA1 S Y OW"),
    ("diez", "D Y EH1 S"),
    ("doce", "D OW1 S EH"),
    ("dos", "D OW1 S"),
    ("es", "EH S"),
    ("frente", "F R EH1 N T EH"),
    ("la", "L AA"),
    ("las", "L AA S"),
    ("lluvia", "Y UW1 V Y AA"),
    ("mañana", "M AA N Y AA1 N AA"),
    ("mar", "M AA1 R"),
    ("mareas", "M AA R EH1 AA S"),
    ("música", "M UW1 S IY K AA"),
    ("más", "M AA1 S"),
    ("noche", "N OW1 CH EH"),
    ("nueve", "N W EH1 V EH"),
    ("ocho", "OW1 CH OW"),
    ("once", "OW1 N S EH"),
    ("radio", "R AA1 DH Y OW"),
    ("seis", "S EY1 S"),
    ("siete", "S Y EH1 T EH"),
    ("son", "S OW N"),
    ("tarde", "T AA1 R DH EH"),
    ("tres", "T R EH1 S"),
    ("una", "UW1 N AA"),
    ("viaje", "B Y AA1 HH EH"),
    ("al", "AA L"),
];

const HOURS: [&str; 12] = [
    "twelve", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    "eleven",
];
const HORAS: [&str; 12] = [
    "doce", "una", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve", "diez",
    "once",
];

/// The voice of a station.
pub(super) fn voice(station: Station) -> Voice {
    let (pitch_hz, smaller, pace, loud) = match station {
        Station::Undertow => (118.0, 1.0, 1.05, 1.6),
        Station::Porchlight => (182.0, 1.14, 0.92, 0.9),
        Station::DosMareas => (196.0, 1.16, 1.02, 0.6),
        Station::Halogen => (128.0, 1.03, 1.1, 1.4),
        // Those on the street do not speak.
        Station::LampRoom | Station::Street | Station::Stage | Station::Drums => {
            (92.0, 0.96, 0.98, 2.2)
        }
    };
    Voice {
        pitch_hz,
        smaller,
        pace,
        loud,
    }
}

/// What a station says before its song of some number.
pub(super) fn said(station: Station, number: u64, air: &OnAir) -> String {
    // The hour that is nearest.
    let hour = (air.hour + 0.5).rem_euclid(24.0) as usize % 24;
    if station == Station::DosMareas {
        return dicho(number, hour, air.is_wet);
    }
    let day = match hour {
        1..12 => "in the morning",
        12..18 => "in the afternoon",
        18..22 => "in the evening",
        _ => "at night",
    };
    let time = format!("It is {} {day}.", HOURS[hour % 12]);
    let is_night = !(6..19).contains(&hour);
    let name = match station {
        Station::Undertow => "This is Undertow.",
        Station::Porchlight => "This is Porchlight.",
        Station::Halogen => "This is Halogen.",
        _ => "This is the Lamp Room.",
    };
    let then = if air.is_wet {
        "Rain on the roads, so drive slow."
    } else {
        match (number % 4, is_night) {
            (0, false) => "The sky is clear over the bay.",
            (0, true) => "Lights on in the canyon.",
            (1, _) => "With you all the long road home.",
            (2, false) => "Turn it up on the coast road.",
            (2, true) => "The pier is bright. Turn it up.",
            _ => "More music, here by the ocean.",
        }
    };
    format!("{name} {time} {then}")
}

fn dicho(number: u64, hour: usize, is_wet: bool) -> String {
    let cual = HORAS[hour % 12];
    let es = if hour % 12 == 1 { "Es la" } else { "Son las" };
    let parte = match hour {
        1..12 => "de la mañana",
        12..20 => "de la tarde",
        _ => "de la noche",
    };
    let luego = if is_wet {
        "Cuidado con la lluvia, despacio."
    } else if number.is_multiple_of(2) {
        "Más música, frente al mar."
    } else {
        "Buen viaje, con música."
    };
    format!("Aquí radio Dos Mareas. {es} {cual} {parte}. {luego}")
}

/// The sounds of what is said, for a [`Speaker`](super::speech::Speaker).
pub(super) fn sounds(said: &str) -> String {
    let mut out = String::new();
    for word in said.split_whitespace() {
        let bare = word.trim_end_matches(['.', ',']).to_lowercase();
        if let Some((_, sounds)) = WORDS.iter().find(|(known, _)| *known == bare) {
            out.push_str(sounds);
            out.push(' ');
        }
        if let Some(pause) = word.strip_prefix(word.trim_end_matches(['.', ',']))
            && !pause.is_empty()
        {
            out.push_str(pause);
            out.push(' ');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::speech::{Speaker, is_sound};
    use super::super::{SAYS_WITHIN_S, Station};
    use super::*;

    #[test]
    fn every_word_can_be_said_and_every_line_fits() {
        for (word, sounds) in WORDS {
            for sound in sounds.split(' ') {
                assert!(is_sound(sound), "{word}: {sound}");
            }
        }
        for station in Station::ALL {
            for number in 0..4 {
                for hour in 0..24 {
                    for is_wet in [false, true] {
                        let air = OnAir {
                            hour: f64::from(hour),
                            is_wet,
                        };
                        let said = said(station, number, &air);
                        for word in said.split_whitespace() {
                            let bare = word.trim_end_matches(['.', ',']).to_lowercase();
                            assert!(WORDS.iter().any(|(known, _)| *known == bare), "{bare}");
                        }
                        let speaker = Speaker::new(voice(station), &sounds(&said), 1);
                        let seconds = speaker.seconds();
                        assert!(seconds < SAYS_WITHIN_S, "{said}: {seconds}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_time_is_told_as_people_tell_it() {
        let at = |station, hour| {
            said(
                station,
                3,
                &OnAir {
                    hour,
                    is_wet: false,
                },
            )
        };
        assert!(at(Station::Undertow, 14.8).contains("It is three in the afternoon."));
        assert!(at(Station::LampRoom, 23.7).contains("It is twelve at night."));
        assert!(at(Station::DosMareas, 13.0).contains("Es la una de la tarde."));
        assert!(at(Station::DosMareas, 9.0).contains("Son las nueve de la mañana."));
    }
}
