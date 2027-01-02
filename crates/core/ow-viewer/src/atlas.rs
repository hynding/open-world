//! The names and borders of the world.

use ow_geo::{Geodetic, great_circle_distance_m};
use ow_wire::{ByteReader, ByteWriter, WireError};
use std::fmt;

/// The first bytes of an atlas file.
const MAGIC: u32 = u32::from_le_bytes(*b"OWAT");
/// The version of the format this crate writes.
pub const ATLAS_FORMAT_VERSION: u16 = 2;
/// The version before, which did not say how many people live anywhere. It is still read.
const WITHOUT_PEOPLE: u16 = 1;
/// Places are kept to a hundred-thousandth of a degree: about a metre.
const PER_DEGREE: f64 = 100_000.0;
/// How far off what a map shows from zoom 0 on is seen from, in metres: web maps
/// halve what they show with each zoom, and a window sees so much from so far.
const ZOOM_ZERO_M: f64 = 1.08e8;
/// The farthest names of what is far less than a continent are written small and
/// near; a country's is no use to who stands in it. How many times nearer than it
/// is first shown a name goes again, for what covers much ground.
const WIDE_GOES_AT: f64 = 1.0 / 40.0;
/// How strongly what is near is preferred in a search: how many heights of the eye
/// away counts as one zoom less important.
const NEAR_HEIGHTS: f64 = 10.0;
/// And how far besides, in metres.
const NEAR_M: f64 = 1_000.0;

/// What a place in the atlas is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PlaceKind {
    /// A country.
    Country,
    /// A state or a province.
    State,
    /// The capital of a country.
    Capital,
    /// Any other city or town.
    City,
    /// An ocean, a sea or a bay.
    Sea,
    /// Mountains, a desert, an island or other land with a name.
    Land,
    /// A part of a city that is built in full.
    Neighbourhood,
    /// A building, a park or another thing people look for there.
    Landmark,
    /// A street there.
    Street,
}

impl PlaceKind {
    const ALL: [Self; 9] = [
        Self::Country,
        Self::State,
        Self::Capital,
        Self::City,
        Self::Sea,
        Self::Land,
        Self::Neighbourhood,
        Self::Landmark,
        Self::Street,
    ];

    /// Whether it lies in a part of the world that is built in full. Its name is
    /// shown there from the tiles, so the atlas has it only to be found.
    pub fn is_local(self) -> bool {
        matches!(self, Self::Neighbourhood | Self::Landmark | Self::Street)
    }

    /// Whether it covers so much ground that its name goes from near by.
    fn is_wide(self) -> bool {
        matches!(self, Self::Country | Self::State | Self::Sea | Self::Land)
    }

    /// What it is, in a word, for a list of what was found.
    pub fn word(self) -> &'static str {
        match self {
            Self::Country => "country",
            Self::State => "state",
            Self::Capital => "capital",
            Self::City => "city",
            Self::Sea => "sea",
            Self::Land => "land",
            Self::Neighbourhood => "neighbourhood",
            Self::Landmark => "landmark",
            Self::Street => "street",
        }
    }
}

/// A place with a name.
#[derive(Debug, Clone, PartialEq)]
pub struct AtlasPlace {
    /// The name.
    pub name: String,
    /// What it is in, such as "California, United States of America". May be empty.
    pub within: String,
    /// What it is.
    pub kind: PlaceKind,
    /// Where its name belongs, in degrees north.
    pub latitude_deg: f64,
    /// And in degrees east.
    pub longitude_deg: f64,
    /// The zoom of a web map it is shown from: 0 for the whole world, one more for
    /// each time the map is twice as large. Less is more important.
    pub zoom: f32,
    /// How many people live there, or 0 where that is not known or means nothing.
    pub people: u32,
}

impl AtlasPlace {
    /// Where it is, at the level of the ellipsoid.
    pub fn at(&self) -> Geodetic {
        Geodetic::from_degrees(self.latitude_deg, self.longitude_deg, 0.0)
    }

    /// Whether its name is shown from so far off, in metres.
    pub fn is_shown_from(&self, distance_m: f64) -> bool {
        let reach = names_reach_m(self.zoom);
        !self.kind.is_local()
            && distance_m <= reach
            && !(self.kind.is_wide() && distance_m < reach * WIDE_GOES_AT)
    }
}

/// How far off what a web map shows from a zoom on is shown from, in metres.
pub fn names_reach_m(zoom: f32) -> f64 {
    ZOOM_ZERO_M / f64::from(zoom).exp2()
}

/// What a border is between.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorderKind {
    /// Two countries.
    Countries,
    /// Two countries that do not agree on it.
    Disputed,
    /// Two states or provinces of a country.
    States,
}

/// A line between countries or states.
#[derive(Debug, Clone, PartialEq)]
pub struct Border {
    /// What it is between.
    pub kind: BorderKind,
    /// The zoom of a web map it is shown from.
    pub zoom: f32,
    /// Its points, in degrees east and north.
    pub points_deg: Vec<(f64, f64)>,
}

/// A part of the world that is built in full, where someone can step in and play.
#[derive(Debug, Clone, PartialEq)]
pub struct AtlasArea {
    /// What it is called.
    pub name: String,
    /// Its western, southern, eastern and northern edges, in degrees.
    pub edges_deg: [f64; 4],
}

impl AtlasArea {
    /// Whether a place lies in it.
    pub fn contains(&self, at: Geodetic) -> bool {
        let [west, south, east, north] = self.edges_deg;
        (west..=east).contains(&at.longitude_deg()) && (south..=north).contains(&at.latitude_deg())
    }

    /// Its middle, at the level of the ellipsoid.
    pub fn middle(&self) -> Geodetic {
        let [west, south, east, north] = self.edges_deg;
        Geodetic::from_degrees((south + north) / 2.0, (west + east) / 2.0, 0.0)
    }
}

/// Why an atlas could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AtlasError {
    /// It is no atlas.
    NotAnAtlas,
    /// It is of a version this build does not read.
    Version(u16),
    /// It is damaged.
    Damaged(WireError),
    /// It holds a number that nothing can have there.
    OutOfRange,
}

impl fmt::Display for AtlasError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAnAtlas => write!(f, "this is not an atlas"),
            Self::Version(version) => write!(
                f,
                "the atlas is of version {version}, and this build reads {ATLAS_FORMAT_VERSION}"
            ),
            Self::Damaged(error) => write!(f, "the atlas is damaged: {error}"),
            Self::OutOfRange => write!(f, "the atlas holds a number that cannot be"),
        }
    }
}

impl std::error::Error for AtlasError {}

impl From<WireError> for AtlasError {
    fn from(error: WireError) -> Self {
        Self::Damaged(error)
    }
}

/// A place that was found.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Found<'a> {
    /// The place.
    pub place: &'a AtlasPlace,
    /// How well it fits, less being better: first how its name fits what was
    /// typed, then how important and how near it is.
    pub order: (u8, f64),
}

/// The names and borders of the world.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Atlas {
    /// The places, in no order that matters.
    pub places: Vec<AtlasPlace>,
    /// The borders.
    pub borders: Vec<Border>,
    /// The parts of the world that are built in full.
    pub areas: Vec<AtlasArea>,
    /// Each place's name and what it is in, as they are compared.
    folded: Vec<(String, String)>,
}

/// A letter without its accent.
fn plain(letter: char) -> &'static str {
    match letter {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' | 'ạ' | 'ả' | 'ấ' | 'ầ' | 'ậ' | 'ắ'
        | 'ằ' | 'ặ' => "a",
        'æ' => "ae",
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => "c",
        'ď' | 'đ' | 'ð' | 'ḑ' | 'ḍ' => "d",
        'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' | 'ế' | 'ề' | 'ệ' | 'ə' => {
            "e"
        }
        'ĝ' | 'ğ' | 'ġ' | 'ģ' => "g",
        'ĥ' | 'ħ' | 'ḩ' | 'ḥ' => "h",
        'ì' | 'í' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' | 'ị' => "i",
        'ĵ' => "j",
        'ķ' | 'ḱ' | 'ḳ' => "k",
        'ĺ' | 'ļ' | 'ľ' | 'ł' => "l",
        'ñ' | 'ń' | 'ņ' | 'ň' => "n",
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ŏ' | 'ő' | 'ơ' | 'ọ' | 'ố' | 'ồ' | 'ộ' | 'ớ'
        | 'ờ' => "o",
        'œ' => "oe",
        'ŕ' | 'ŗ' | 'ř' => "r",
        'ś' | 'ŝ' | 'ş' | 'š' | 'ș' | 'ṣ' => "s",
        'ß' => "ss",
        'ţ' | 'ť' | 'ț' | 'ṭ' => "t",
        'þ' => "th",
        'ù' | 'ú' | 'û' | 'ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' | 'ư' | 'ụ' | 'ừ' | 'ứ' => {
            "u"
        }
        'ŵ' => "w",
        'ý' | 'ÿ' | 'ŷ' | 'ỳ' => "y",
        'ź' | 'ż' | 'ž' | 'ẓ' => "z",
        _ => "",
    }
}

/// A name as it is compared: small letters without accents, and a single space
/// for whatever else stands between them.
pub fn folded(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for letter in name.chars().flat_map(char::to_lowercase) {
        let bare = plain(letter);
        if !bare.is_empty() {
            out.push_str(bare);
        } else if letter.is_alphanumeric() {
            out.push(letter);
        } else if !matches!(letter, '\'' | '’' | '‘' | 'ʻ' | '`' | '\u{307}')
            && !out.is_empty()
            && !out.ends_with(' ')
        {
            out.push(' ');
        }
    }
    out.truncate(out.trim_end().len());
    out
}

/// How well a name fits what was typed: less is better.
fn fit(name: &str, within: &str, query: &str) -> Option<u8> {
    if name == query {
        return Some(0);
    }
    if name.starts_with(query) {
        return Some(1);
    }
    if name.split(' ').any(|word| query.starts_with(word))
        && let Some(rest) = query.strip_prefix(name)
        && rest.starts_with(' ')
        && rest
            .split_whitespace()
            .all(|word| within.split(' ').any(|of| of.starts_with(word)))
    {
        // "paris texas" says which Paris is meant.
        return Some(0);
    }
    if name
        .match_indices(query)
        .any(|(at, _)| name.get(..at).is_some_and(|before| before.ends_with(' ')))
    {
        return Some(2);
    }
    let mut words = query.split(' ');
    if words.clone().count() > 1
        && words.all(|word| {
            name.split(' ')
                .chain(within.split(' '))
                .any(|of| of.starts_with(word))
        })
    {
        return Some(3);
    }
    (query.len() > 2 && name.contains(query)).then_some(4)
}

fn fixed(degrees: f64) -> i64 {
    (degrees * PER_DEGREE).round() as i64
}

impl Atlas {
    /// An atlas of these places, borders and built parts of the world.
    pub fn new(places: Vec<AtlasPlace>, borders: Vec<Border>, areas: Vec<AtlasArea>) -> Self {
        let folded = places
            .iter()
            .map(|place| (folded(&place.name), folded(&place.within)))
            .collect();
        Self {
            places,
            borders,
            areas,
            folded,
        }
    }

    /// The places whose names fit what was typed, the best first and at most
    /// `most`, for an eye at `eye`. Letter case and accents do not matter, and
    /// what a place is in may be typed after it. Of names that fit as well, what is
    /// important comes before what is not, and what is near before what is far:
    /// from over a city its own streets, and from space the capitals.
    pub fn search(&self, query: &str, eye: Geodetic, most: usize) -> Vec<Found<'_>> {
        let query = folded(query);
        if query.is_empty() {
            return Vec::new();
        }
        let near_m = eye.height_m.max(0.0) * NEAR_HEIGHTS + NEAR_M;
        let mut found: Vec<Found<'_>> = self
            .places
            .iter()
            .zip(&self.folded)
            .filter_map(|(place, (name, within))| {
                let fits = fit(name, within, &query)?;
                let away = (1.0 + great_circle_distance_m(eye, place.at()) / near_m).log2();
                Some(Found {
                    place,
                    order: (fits, f64::from(place.zoom) + away),
                })
            })
            .collect();
        found.sort_by(|a, b| {
            let fits = a.order.0.cmp(&b.order.0);
            fits.then(a.order.1.total_cmp(&b.order.1))
                .then_with(|| a.place.name.cmp(&b.place.name))
        });
        found.truncate(most);
        found
    }

    /// The bytes of its file.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = ByteWriter::new();
        out.u32(MAGIC);
        out.u16(ATLAS_FORMAT_VERSION);
        // What places are in is said many times over, so it is kept once.
        let mut within: Vec<&str> = self.places.iter().map(|at| at.within.as_str()).collect();
        within.sort_unstable();
        within.dedup();
        out.varint(within.len() as u64);
        for text in &within {
            out.string(text);
        }
        out.varint(self.places.len() as u64);
        for place in &self.places {
            out.string(&place.name);
            let of = within.binary_search(&place.within.as_str()).unwrap_or(0);
            out.varint(of as u64);
            let kind = PlaceKind::ALL.iter().position(|kind| *kind == place.kind);
            out.u8(kind.unwrap_or(0) as u8);
            out.signed_varint(fixed(place.latitude_deg));
            out.signed_varint(fixed(place.longitude_deg));
            out.f32(place.zoom);
            out.varint(u64::from(place.people));
        }
        out.varint(self.borders.len() as u64);
        for border in &self.borders {
            out.u8(match border.kind {
                BorderKind::Countries => 0,
                BorderKind::Disputed => 1,
                BorderKind::States => 2,
            });
            out.f32(border.zoom);
            out.varint(border.points_deg.len() as u64);
            let mut last = (0, 0);
            for (east, north) in &border.points_deg {
                let at = (fixed(*east), fixed(*north));
                out.signed_varint(at.0 - last.0);
                out.signed_varint(at.1 - last.1);
                last = at;
            }
        }
        out.varint(self.areas.len() as u64);
        for area in &self.areas {
            out.string(&area.name);
            for edge in area.edges_deg {
                out.signed_varint(fixed(edge));
            }
        }
        out.into_bytes()
    }

    /// Reads the bytes of an atlas file.
    pub fn decode(bytes: &[u8]) -> Result<Self, AtlasError> {
        let mut reader = ByteReader::new(bytes);
        if reader.u32().ok() != Some(MAGIC) {
            return Err(AtlasError::NotAnAtlas);
        }
        let version = reader.u16()?;
        if ![WITHOUT_PEOPLE, ATLAS_FORMAT_VERSION].contains(&version) {
            return Err(AtlasError::Version(version));
        }
        let malformed = || AtlasError::OutOfRange;
        let mut within = Vec::new();
        for _ in 0..reader.count(1)? {
            within.push(reader.string()?.to_owned());
        }
        let mut places = Vec::new();
        for _ in 0..reader.count(9)? {
            let name = reader.string()?.to_owned();
            let of = usize::try_from(reader.varint()?).map_err(|_| malformed())?;
            let kind = PlaceKind::ALL.get(usize::from(reader.u8()?)).copied();
            let latitude_deg = reader.signed_varint()? as f64 / PER_DEGREE;
            let longitude_deg = reader.signed_varint()? as f64 / PER_DEGREE;
            places.push(AtlasPlace {
                name,
                within: within.get(of).cloned().ok_or_else(malformed)?,
                kind: kind.ok_or_else(malformed)?,
                latitude_deg: checked(latitude_deg, 90.0)?,
                longitude_deg: checked(longitude_deg, 180.0)?,
                zoom: reader.f32()?,
                people: if version == WITHOUT_PEOPLE {
                    0
                } else {
                    u32::try_from(reader.varint()?).map_err(|_| malformed())?
                },
            });
        }
        let mut borders = Vec::new();
        for _ in 0..reader.count(6)? {
            let kind = match reader.u8()? {
                0 => BorderKind::Countries,
                1 => BorderKind::Disputed,
                2 => BorderKind::States,
                _ => return Err(malformed()),
            };
            let zoom = reader.f32()?;
            let mut points_deg = Vec::new();
            let mut last = (0_i64, 0_i64);
            for _ in 0..reader.count(2)? {
                last = (
                    last.0.saturating_add(reader.signed_varint()?),
                    last.1.saturating_add(reader.signed_varint()?),
                );
                points_deg.push((
                    checked(last.0 as f64 / PER_DEGREE, 180.0)?,
                    checked(last.1 as f64 / PER_DEGREE, 90.0)?,
                ));
            }
            borders.push(Border {
                kind,
                zoom,
                points_deg,
            });
        }
        let mut areas = Vec::new();
        for _ in 0..reader.count(5)? {
            let name = reader.string()?.to_owned();
            let mut edges_deg = [0.0; 4];
            for (edge, most) in edges_deg.iter_mut().zip([180.0, 90.0, 180.0, 90.0]) {
                *edge = checked(reader.signed_varint()? as f64 / PER_DEGREE, most)?;
            }
            areas.push(AtlasArea { name, edges_deg });
        }
        Ok(Self::new(places, borders, areas))
    }
}

/// An angle that is no farther from zero than it can be.
fn checked(degrees: f64, most: f64) -> Result<f64, AtlasError> {
    if degrees.abs() <= most {
        Ok(degrees)
    } else {
        Err(AtlasError::OutOfRange)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(name: &str, within: &str, kind: PlaceKind, at: (f64, f64), zoom: f32) -> AtlasPlace {
        AtlasPlace {
            name: name.to_owned(),
            within: within.to_owned(),
            kind,
            latitude_deg: at.0,
            longitude_deg: at.1,
            zoom,
            people: if kind == PlaceKind::City { 400_000 } else { 0 },
        }
    }

    fn atlas() -> Atlas {
        use PlaceKind::{Capital, City, Country, Landmark, Neighbourhood, Street};
        Atlas::new(
            vec![
                place("Paris", "France", Capital, (48.866_67, 2.333_33), 2.1),
                place("Paris", "Texas, United States", City, (33.66, -95.55), 8.0),
                place("São Paulo", "Brazil", City, (-23.56, -46.63), 2.1),
                place("France", "", Country, (46.7, 2.5), 1.7),
                place("Venice", "Veneto, Italy", City, (45.44, 12.33), 6.0),
                place(
                    "Venice",
                    "California",
                    Neighbourhood,
                    (33.991, -118.46),
                    12.5,
                ),
                place(
                    "Santa Monica Pier",
                    "California",
                    Landmark,
                    (34.008_6, -118.498_6),
                    13.0,
                ),
                place("Pier Avenue", "California", Street, (34.0, -118.48), 15.0),
            ],
            vec![Border {
                kind: BorderKind::Disputed,
                zoom: 1.0,
                points_deg: vec![(-180.0, 60.0), (-179.5, 60.25), (12.000_01, -4.0)],
            }],
            vec![AtlasArea {
                name: "Santa Monica".to_owned(),
                edges_deg: [-118.6, 33.98, -118.44, 34.13],
            }],
        )
    }

    fn first<'a>(atlas: &'a Atlas, query: &str, height_m: f64) -> &'a AtlasPlace {
        let eye = Geodetic::from_degrees(34.0, -118.5, height_m);
        atlas.search(query, eye, 5).first().unwrap().place
    }

    #[test]
    fn an_atlas_comes_back_from_its_file_as_it_was() {
        let atlas = atlas();
        let bytes = atlas.encode();
        assert_eq!(Atlas::decode(&bytes).unwrap(), atlas);
        assert_eq!(Atlas::decode(b"OWTTxxxx"), Err(AtlasError::NotAnAtlas));
        for cut in 6..bytes.len() {
            assert!(Atlas::decode(bytes.get(..cut).unwrap()).is_err());
        }
        let mut newer = bytes;
        *newer.get_mut(4).unwrap() = 99;
        assert_eq!(Atlas::decode(&newer), Err(AtlasError::Version(99)));
    }

    #[test]
    fn names_are_found_without_their_accents_and_by_what_they_are_in() {
        let atlas = atlas();
        assert_eq!(first(&atlas, "sao pau", 1.0e7).name, "São Paulo");
        assert_eq!(first(&atlas, "PARIS", 1.0e7).within, "France");
        assert_eq!(
            first(&atlas, "paris, tex", 1.0e7).within,
            "Texas, United States"
        );
        assert_eq!(first(&atlas, "pier", 500.0).name, "Pier Avenue");
        assert_eq!(
            first(&atlas, "monica pier", 500.0).name,
            "Santa Monica Pier"
        );
        assert!(
            atlas
                .search(" - ", Geodetic::from_degrees(0.0, 0.0, 1.0), 5)
                .is_empty()
        );
    }

    #[test]
    fn what_is_near_is_meant_from_near_by_and_what_is_important_from_space() {
        let atlas = atlas();
        assert_eq!(first(&atlas, "venice", 500.0).within, "California");
        assert_eq!(
            first(&atlas, "venice", 14_000_000.0).within,
            "Veneto, Italy"
        );
    }

    #[test]
    fn names_come_as_the_eye_comes_nearer_and_wide_ones_go_again() {
        let atlas = atlas();
        let of = |name: &str| atlas.places.iter().find(|at| at.name == name).unwrap();
        let (france, paris, pier) = (of("France"), of("Paris"), of("Santa Monica Pier"));
        assert!(france.is_shown_from(2.0e7) && !france.is_shown_from(2.0e5));
        assert!(!paris.is_shown_from(4.0e7) && paris.is_shown_from(2.0e4));
        assert!(!pier.is_shown_from(100.0));
    }

    #[test]
    fn a_built_part_of_the_world_knows_what_lies_in_it() {
        let atlas = atlas();
        let area = atlas.areas.first().unwrap();
        assert!(area.contains(Geodetic::from_degrees(34.01, -118.5, 90.0)));
        assert!(area.contains(area.middle()));
        assert!(!area.contains(Geodetic::from_degrees(34.01, -118.3, 0.0)));
    }
}
