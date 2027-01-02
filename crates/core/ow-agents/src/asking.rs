//! What somebody is asked in a player's own words, as far as a few hundred words and phrases
//! tell.
//!
//! No model of language stands behind it: whatever is typed is held against lists of phrases
//! in English, Spanish and Arabic, and the longest phrase in it says what is asked. What is in no list
//! is not understood, and people say so.

/// Somewhere a player may want to go.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Goal {
    /// Somewhere to eat or have a coffee.
    Food,
    /// A shop with food to take home.
    Groceries,
    /// A shop with clothes.
    Clothes,
    /// A shop with tools.
    Tools,
    /// A shop with what sports need.
    Sports,
    /// A filling station.
    Petrol,
    /// Any shop at all.
    Shop,
    /// A clinic or a hospital.
    Doctor,
    /// The police station.
    Police,
    /// A stop of the trams.
    Tram,
    /// An office where there may be work.
    Office,
    /// A bank.
    Bank,
    /// A church.
    Church,
    /// A library.
    Library,
    /// A gallery.
    Gallery,
    /// A gym.
    Gym,
    /// A hotel.
    Hotel,
    /// A school.
    School,
    /// A hair salon.
    Salon,
}

/// What somebody can be asked or told.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Question {
    /// A greeting.
    Hello,
    /// How they are.
    HowAreYou,
    /// What they are called.
    Name,
    /// What they do.
    Work,
    /// Whether they have work to give.
    ForWork,
    /// What the weather will be like.
    Weather,
    /// What is happening near by.
    News,
    /// The way to somewhere, if it was said where to.
    Way(Option<Goal>),
    /// What there is to do.
    ToDo,
    /// Where they live, or what brings them to where they are.
    Home,
    /// What they think of whoever asks.
    You,
    /// What time it is.
    Time,
    /// When the sea is high and low.
    Tide,
    /// When the sun sets.
    Sunset,
    /// Something to laugh about.
    Joke,
    /// Thanks.
    Thanks,
    /// That somebody is sorry.
    Sorry,
    /// Rude words.
    Insult,
    /// Help, or what can be asked at all.
    Help,
    /// A farewell.
    Goodbye,
}

use Question::{
    ForWork, Goodbye, Hello, Help, Home, HowAreYou, Insult, Joke, Name, News, Sorry, Sunset,
    Thanks, Tide, Time, ToDo, Weather, Work, You,
};

/// What is asked by each phrase. A word that ends in "*" may go on.
const PHRASES: &[(Question, &[&str])] = &[
    (
        Hello,
        &[
            "hello",
            "hi",
            "hey",
            "good morning",
            "good afternoon",
            "good evening",
            "hola",
            "buenos dias",
            "buenas",
            "buenas tardes",
            "buenas noches",
        ],
    ),
    (
        HowAreYou,
        &[
            "how are you",
            "how are things",
            "how is it going",
            "hows it going",
            "how do you do",
            "you ok",
            "you okay",
            "are you all right",
            "are you alright",
            "whats up",
            "how is your day",
            "hows your day",
            "como estas",
            "como esta usted",
            "que tal",
            "como te va",
            "como va",
        ],
    ),
    (
        Name,
        &[
            "your name",
            "who are you",
            "what are you called",
            "como te llamas",
            "como se llama usted",
            "tu nombre",
            "quien eres",
        ],
    ),
    (
        Work,
        &[
            "what do you do",
            "your job",
            "your work",
            "do you work",
            "where do you work",
            "are you working",
            "for a living",
            "your day job",
            "a que te dedicas",
            "tu trabajo",
            "donde trabajas",
            "trabajas",
            "en que trabajas",
        ],
    ),
    (
        ForWork,
        &[
            "any work",
            "need a job",
            "looking for work",
            "a job for me",
            "work for me",
            "need money",
            "earn money",
            "earn some money",
            "hay trabajo",
            "busco trabajo",
            "necesito trabajo",
            "ganar dinero",
        ],
    ),
    (
        Weather,
        &[
            "weather",
            "rain*",
            "forecast",
            "sunny",
            "storm*",
            "fog",
            "foggy",
            "umbrella",
            "is it going to rain",
            "wind",
            "windy",
            "tiempo hace",
            "el tiempo",
            "llover",
            "llueve",
            "lluvia",
            "tormenta",
            "niebla",
            "paraguas",
            "va a llover",
            "viento",
        ],
    ),
    (
        News,
        &[
            "happening",
            "going on",
            "news",
            "what happened",
            "anything new",
            "events",
            "going on here",
            "any trouble",
            "que pasa",
            "que ocurre",
            "que ha pasado",
            "noticias",
            "novedades",
            "algo nuevo",
        ],
    ),
    (
        ToDo,
        &[
            "to do here",
            "to do around here",
            "what is there to do",
            "things to do",
            "anything to do",
            "something to do",
            "what can i do",
            "what should i do",
            "bored",
            "fun",
            "to see here",
            "worth seeing",
            "what should i see",
            "recommend*",
            "que hacer",
            "que se puede hacer",
            "que ver",
            "me aburro",
            "algo divertido",
            "recomienda*",
        ],
    ),
    (
        Home,
        &[
            "do you live",
            "where do you live",
            "you live here",
            "live near here",
            "are you from here",
            "where are you from",
            "from around here",
            "your home",
            "your house",
            "your family",
            "what is this place",
            "what brings you here",
            "why are you here",
            "what are you doing here",
            "vives aqui",
            "donde vives",
            "eres de aqui",
            "de donde eres",
            "tu casa",
            "tu familia",
            "que es este sitio",
            "que haces aqui",
            "que te trae",
        ],
    ),
    (
        You,
        &[
            "do you know me",
            "do you remember me",
            "remember me",
            "think of me",
            "do you like me",
            "who am i",
            "how do i look",
            "me conoces",
            "te acuerdas de mi",
            "que piensas de mi",
            "quien soy",
        ],
    ),
    (
        Time,
        &[
            "what time is it",
            "the time",
            "what time",
            "how late is it",
            "que hora es",
            "que hora",
            "la hora",
        ],
    ),
    (
        Tide,
        &[
            "tide*",
            "high water",
            "low water",
            "marea*",
            "pleamar",
            "bajamar",
        ],
    ),
    (
        Sunset,
        &[
            "sunset",
            "sundown",
            "when does the sun set",
            "when does it get dark",
            "get dark",
            "puesta de sol",
            "cuando anochece",
            "anochece",
        ],
    ),
    (
        Joke,
        &[
            "joke",
            "make me laugh",
            "something funny",
            "chiste",
            "hazme reir",
            "algo gracioso",
        ],
    ),
    (
        Thanks,
        &[
            "thanks",
            "thank you",
            "thx",
            "cheers",
            "gracias",
            "te lo agradezco",
        ],
    ),
    (
        Sorry,
        &[
            "sorry",
            "i apologise",
            "i apologize",
            "forgive me",
            "my apologies",
            "perdon",
            "perdona",
            "lo siento",
            "disculpa",
            "disculpe",
        ],
    ),
    (
        Insult,
        &[
            "idiot",
            "stupid",
            "shut up",
            "i hate you",
            "you suck",
            "loser",
            "you are ugly",
            "moron",
            "fool",
            "idiota",
            "estupido",
            "estupida",
            "tonto",
            "tonta",
            "callate",
            "te odio",
            "imbecil",
        ],
    ),
    (
        Help,
        &[
            "help",
            "what can i ask",
            "what do you know",
            "ayuda",
            "ayudame",
            "que sabes",
            "que puedo preguntar",
        ],
    ),
    (
        Goodbye,
        &[
            "bye",
            "goodbye",
            "good bye",
            "see you",
            "see you later",
            "take care",
            "good night",
            "farewell",
            "adios",
            "hasta luego",
            "hasta pronto",
            "nos vemos",
        ],
    ),
];

/// What says that somebody asks the way.
const WAYS: &[&str] = &[
    "where",
    "where is",
    "wheres",
    "where can i find",
    "where can i get",
    "how do i get to",
    "how do i get",
    "how do i find",
    "the way to",
    "directions",
    "which way",
    "nearest",
    "closest",
    "is there a",
    "looking for",
    "take me to",
    "lost",
    "i am lost",
    "donde",
    "donde esta",
    "donde hay",
    "como llego",
    "como voy",
    "el camino",
    "mas cercano",
    "mas cercana",
    "cerca",
    "hay un",
    "hay una",
    "busco",
    "me he perdido",
    "estoy perdido",
    "estoy perdida",
];

/// The words for places.
const GOALS: &[(Goal, &[&str])] = &[
    (
        Goal::Food,
        &[
            "eat",
            "food",
            "hungry",
            "restaurant*",
            "cafe*",
            "coffee",
            "lunch",
            "dinner",
            "breakfast",
            "drink",
            "thirsty",
            "bakery",
            "pizza",
            "taco*",
            "burger*",
            "comer",
            "comida",
            "hambre",
            "restaurante*",
            "cafeteria",
            "almorzar",
            "cenar",
            "desayunar",
            "beber",
            "sed",
            "panaderia",
        ],
    ),
    (
        Goal::Groceries,
        &[
            "grocer*",
            "supermarket",
            "supermercado",
            "convenience store",
            "milk",
            "bread",
            "comestibles",
            "leche",
            "pan",
        ],
    ),
    (
        Goal::Clothes,
        &[
            "clothes", "clothing", "shirt*", "shoes", "ropa", "camisa*", "zapatos",
        ],
    ),
    (
        Goal::Tools,
        &[
            "tool*",
            "hardware",
            "hammer",
            "herramienta*",
            "ferreteria",
            "martillo",
        ],
    ),
    (
        Goal::Sports,
        &[
            "sport*",
            "surf shop",
            "surfboard",
            "fishing rod",
            "bike shop",
            "deporte*",
            "tabla de surf",
            "cana de pescar",
        ],
    ),
    (
        Goal::Petrol,
        &[
            "petrol",
            "gas",
            "gasoline",
            "gas station",
            "fuel",
            "filling station",
            "gasolina",
            "gasolinera",
        ],
    ),
    (
        Goal::Shop,
        &[
            "shop", "shops", "store", "stores", "buy", "tienda*", "comprar",
        ],
    ),
    (
        Goal::Doctor,
        &[
            "doctor",
            "clinic",
            "hospital",
            "nurse",
            "hurt",
            "bleeding",
            "medic*",
            "clinica",
            "enfermer*",
            "herido",
            "herida",
        ],
    ),
    (
        Goal::Police,
        &["police", "cops", "police station", "policia", "comisaria"],
    ),
    (
        Goal::Tram,
        &[
            "tram*", "train*", "metro", "station", "tranvia*", "tren*", "estacion",
        ],
    ),
    (Goal::Office, &["office*", "oficina*"]),
    (Goal::Bank, &["bank", "cash", "banco", "dinero en efectivo"]),
    (
        Goal::Church,
        &["church", "chapel", "pray", "iglesia", "capilla", "rezar"],
    ),
    (Goal::Library, &["library", "book*", "biblioteca", "libro*"]),
    (
        Goal::Gallery,
        &[
            "gallery",
            "museum",
            "art",
            "paintings",
            "galeria",
            "museo",
            "arte",
            "cuadros",
        ],
    ),
    (
        Goal::Gym,
        &["gym", "work out", "workout", "gimnasio", "entrenar"],
    ),
    (
        Goal::Hotel,
        &[
            "hotel*",
            "sleep",
            "bed",
            "a room",
            "dormir",
            "cama",
            "una habitacion",
        ],
    ),
    (Goal::School, &["school", "escuela", "colegio"]),
    (
        Goal::Salon,
        &["hair*", "barber*", "salon", "peluquer*", "corte de pelo"],
    ),
];

/// What is asked by each phrase in Arabic, as [`plain_words`] leaves its letters.
const ARABIC_PHRASES: &[(Question, &[&str])] = &[
    (
        Hello,
        &["مرحبا", "اهلا", "سلام عليكم", "صباح خير", "مساء خير", "هاي"],
    ),
    (
        HowAreYou,
        &[
            "كيف حالك",
            "كيفك",
            "كيف انت",
            "شلونك",
            "ازيك",
            "كيف يومك",
            "ما اخبارك",
        ],
    ),
    (Name, &["ما اسمك", "اسمك", "من انت", "شو اسمك"]),
    (
        Work,
        &[
            "ماذا تعمل",
            "ما عملك",
            "اين تعمل",
            "وظيفتك",
            "شو شغلك",
            "ما مهنتك",
        ],
    ),
    (
        ForWork,
        &[
            "ابحث عن عمل",
            "احتاج عملا",
            "احتاج عمل",
            "هل يوجد عمل",
            "هل عندك عمل",
            "اريد عملا",
            "احتاج مال",
            "اكسب مال",
        ],
    ),
    (
        Weather,
        &[
            "طقس",
            "جو",
            "الجو",
            "مطر*",
            "تمطر",
            "ستمطر",
            "هل ستمطر",
            "عاصفه",
            "ضباب",
            "رياح",
            "ريح",
            "مظله",
        ],
    ),
    (
        News,
        &[
            "اخبار",
            "ماذا يحدث",
            "ماذا يحدث هنا",
            "ماذا يجري",
            "ماذا حدث",
            "ما جديد",
            "هل من جديد",
        ],
    ),
    (
        ToDo,
        &[
            "ماذا افعل",
            "ماذا افعل هنا",
            "ماذا يمكنني ان افعل",
            "ملل",
            "اشعر ملل",
            "شيء ممتع",
            "بماذا تنصحني",
            "يستحق زياره",
        ],
    ),
    (
        Home,
        &[
            "اين تسكن",
            "اين تعيش",
            "من اين انت",
            "هل تعيش هنا",
            "هل تسكن هنا",
            "بيتك",
            "عايلتك",
            "ما هذا مكان",
            "ماذا تفعل هنا",
            "لماذا انت هنا",
        ],
    ),
    (
        You,
        &["هل تعرفني", "هل تتذكرني", "تتذكرني", "من انا", "ما رايك بي"],
    ),
    (Time, &["كم ساعه", "ما وقت", "كم وقت", "ما ساعه"]),
    (Tide, &["المد", "مد", "جزر", "المد جزر"]),
    (Sunset, &["غروب", "متي تغرب شمس", "متي يحل ظلام"]),
    (Joke, &["نكته", "اضحكني", "شيء مضحك"]),
    (Thanks, &["شكرا", "شكرا جزيلا", "اشكرك"]),
    (
        Sorry,
        &["اسف", "اسفه", "انا اسف", "اعتذر", "عذرا", "سامحني"],
    ),
    (Insult, &["غبي", "غبيه", "احمق", "اخرس", "اكرهك", "تافه"]),
    (
        Help,
        &["مساعده", "ساعدني", "ماذا يمكنني ان اسال", "ماذا تعرف"],
    ),
    (
        Goodbye,
        &[
            "وداعا",
            "مع سلامه",
            "الي لقاء",
            "باي",
            "اراك لاحقا",
            "تصبح علي خير",
        ],
    ),
];

/// What says in Arabic that somebody asks the way.
const ARABIC_WAYS: &[&str] = &[
    "اين",
    "وين",
    "فين",
    "اين اجد",
    "كيف اصل",
    "كيف اصل الي",
    "كيف اذهب الي",
    "طريق",
    "طريق الي",
    "اقرب",
    "ابحث عن",
    "هل يوجد",
    "تهت",
    "انا تايه",
    "ضعت",
    "خذني الي",
    "دلني علي",
];

/// The words for places in Arabic.
const ARABIC_GOALS: &[(Goal, &[&str])] = &[
    (
        Goal::Food,
        &[
            "طعام",
            "اكل",
            "مطعم*",
            "مطاعم",
            "مقهي",
            "قهوه",
            "جايع",
            "جوعان",
            "غداء",
            "عشاء",
            "فطور",
            "اشرب",
            "عطشان",
            "مخبز",
            "بيتزا",
        ],
    ),
    (
        Goal::Groceries,
        &["بقاله", "سوبرماركت", "حليب", "خبز", "خضار"],
    ),
    (Goal::Clothes, &["ملابس", "قميص", "حذاء", "احذيه", "ثياب"]),
    (Goal::Tools, &["ادوات", "معدات", "مطرقه"]),
    (Goal::Sports, &["رياضه", "رياضي*", "لوح امواج", "صناره"]),
    (Goal::Petrol, &["بنزين", "وقود", "محطه وقود", "محطه بنزين"]),
    (
        Goal::Shop,
        &[
            "متجر",
            "متاجر",
            "محل",
            "محلات",
            "دكان",
            "سوق",
            "اشتري",
            "تسوق",
        ],
    ),
    (
        Goal::Doctor,
        &[
            "طبيب",
            "دكتور",
            "مستشفي",
            "عياده",
            "ممرض*",
            "مصاب",
            "جريح",
            "انزف",
            "اسعاف",
        ],
    ),
    (Goal::Police, &["شرطه", "مركز شرطه", "قسم شرطه"]),
    (Goal::Tram, &["ترام", "قطار*", "مترو", "محطه", "محطه قطار"]),
    (Goal::Office, &["مكتب", "مكاتب"]),
    (Goal::Bank, &["بنك", "مصرف", "نقود"]),
    (Goal::Church, &["كنيسه", "اصلي"]),
    (Goal::Library, &["مكتبه", "كتاب", "كتب"]),
    (Goal::Gallery, &["معرض", "متحف", "فن", "الفن", "لوحات"]),
    (Goal::Gym, &["نادي رياضي", "صاله رياضيه", "جيم", "تمرين"]),
    (Goal::Hotel, &["فندق*", "فنادق", "انام", "سرير", "غرفه"]),
    (Goal::School, &["مدرسه", "مدارس"]),
    (Goal::Salon, &["حلاق*", "شعر", "صالون"]),
];

/// How the article and what is written together with it begin a word in Arabic.
const ARABIC_ARTICLES: [&str; 5] = ["وال", "بال", "فال", "ال", "لل"];
/// The shortest word that is taken to have one, in letters.
const ARTICLE_FROM: usize = 5;

/// A word without the Arabic article, which "library" and "the library" differ in.
fn without_article(word: &str) -> &str {
    if word.chars().count() < ARTICLE_FROM {
        return word;
    }
    ARABIC_ARTICLES
        .iter()
        .find_map(|article| word.strip_prefix(article))
        .filter(|rest| rest.chars().count() > 1)
        .unwrap_or(word)
}

/// Words as they are compared: small letters without accents, one space between words and one
/// at each end. In Arabic letters that are often written one for another are one, and the
/// article is left out.
pub fn plain_words(text: &str) -> String {
    let mut plain = String::with_capacity(text.len() + 2);
    plain.push(' ');
    for letter in text.chars().flat_map(char::to_lowercase) {
        let letter = match letter {
            'á' | 'à' => 'a',
            'é' | 'è' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            'ñ' => 'n',
            'أ' | 'إ' | 'آ' => 'ا',
            'ى' | 'ئ' => 'ي',
            'ة' => 'ه',
            'ؤ' => 'و',
            // The signs over and under Arabic letters, and what draws a word out.
            '\u{64b}'..='\u{652}' | '\u{640}' => continue,
            // "What's" is found as "whats".
            '\'' | '’' => continue,
            letter if letter.is_alphanumeric() => letter,
            _ => ' ',
        };
        if letter != ' ' || !plain.ends_with(' ') {
            plain.push(letter);
        }
    }
    if !plain.ends_with(' ') {
        plain.push(' ');
    }
    if plain.is_ascii() {
        return plain;
    }
    let words: Vec<&str> = plain.split_whitespace().map(without_article).collect();
    if words.is_empty() {
        return plain;
    }
    format!(" {} ", words.join(" "))
}

/// How long the longest of some phrases is that plain words have in them, in letters; 0 if
/// they have none.
fn longest(plain: &str, phrases: &[&str]) -> usize {
    let has = |phrase: &str| {
        let (words, goes_on) = match phrase.strip_suffix('*') {
            Some(start) => (start, true),
            None => (phrase, false),
        };
        plain.match_indices(words).any(|(at, _)| {
            plain[..at].ends_with(' ') && (goes_on || plain[at + words.len()..].starts_with(' '))
        })
    };
    let found = phrases.iter().filter(|phrase| has(phrase));
    found
        .map(|phrase| phrase.chars().count())
        .max()
        .unwrap_or(0)
}

/// Of the entries of two lists the one with the longest phrase that plain words have in them, the
/// first of those that are as long.
fn best<T: Copy>(plain: &str, lists: [&[(T, &[&str])]; 2]) -> Option<(T, usize)> {
    let mut best: Option<(T, usize)> = None;
    for (what, phrases) in lists.into_iter().flatten() {
        let length = longest(plain, phrases);
        if length > best.map_or(0, |(_, length)| length) {
            best = Some((*what, length));
        }
    }
    best
}

/// Where plain words, as from [`plain_words`], ask to go, if they name a kind of place.
pub fn goal_of(plain: &str) -> Option<Goal> {
    best(plain, [GOALS, ARABIC_GOALS]).map(|(goal, _)| goal)
}

/// How long the longest phrase is that asks the way in plain words, in letters, or 0.
fn way_of(plain: &str) -> usize {
    longest(plain, WAYS).max(longest(plain, ARABIC_WAYS))
}

/// Whether plain words, as from [`plain_words`], ask the way.
pub fn asks_the_way(plain: &str) -> bool {
    way_of(plain) > 0
}

/// What is asked in somebody's own words, or `None` if that is not understood.
pub fn understand(text: &str) -> Option<Question> {
    let plain = plain_words(text);
    let asked = best(&plain, [PHRASES, ARABIC_PHRASES]);
    let goal = goal_of(&plain);
    let way = way_of(&plain);
    // "Hello, where is the library?" asks for the library.
    let is_small_talk =
        asked.is_none_or(|(asked, _)| matches!(asked, Hello | Sorry | Thanks | Help));
    if way > 0
        && (is_small_talk
            || asked.is_none_or(|(_, length)| length < way || goal.is_some() && length < way + 4))
    {
        return Some(Question::Way(goal));
    }
    match (asked, goal) {
        (Some((asked, _)), _) if !is_small_talk => Some(asked),
        (_, Some(goal)) => Some(Question::Way(Some(goal))),
        (asked, None) => asked.map(|(asked, _)| asked),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_questions_are_understood_in_three_languages() {
        for (text, asked) in [
            ("Hi!", Hello),
            ("Hey, how's it going?", HowAreYou),
            ("What's your name?", Name),
            ("So what do you do for a living?", Work),
            ("Where do you work?", Work),
            ("is there any work going", ForWork),
            ("Will it rain today?", Weather),
            ("What is the weather like at the beach?", Weather),
            ("What's going on here?", News),
            ("What is there to do around here?", ToDo),
            ("Where do you live?", Home),
            ("where are you from", Home),
            ("Do you remember me?", You),
            ("what time is it", Time),
            ("When is high tide?", Tide),
            ("Thank you!", Thanks),
            ("tell me a joke", Joke),
            ("you are an idiot", Insult),
            ("bye", Goodbye),
            (
                "Where is the nearest library?",
                Question::Way(Some(Goal::Library)),
            ),
            (
                "Hello, how do I get to the bank?",
                Question::Way(Some(Goal::Bank)),
            ),
            ("I'm hungry", Question::Way(Some(Goal::Food))),
            ("I am hurt, help!", Question::Way(Some(Goal::Doctor))),
            ("I'm lost", Question::Way(None)),
            (
                "¿Dónde está la comisaría?",
                Question::Way(Some(Goal::Police)),
            ),
            ("¿Qué tal?", HowAreYou),
            ("¿Va a llover hoy?", Weather),
            ("¿Dónde vives?", Home),
            ("Adiós", Goodbye),
            ("السلام عليكم", Hello),
            ("كيف حالك؟", HowAreYou),
            ("ما أخبارك؟", HowAreYou),
            ("هل ستمطر اليوم؟", Weather),
            ("كيف الطقس على الشاطئ؟", Weather),
            ("كم الساعة الآن؟", Time),
            ("متى المدّ والجزر؟", Tide),
            ("من أين أنت؟", Home),
            ("ماذا يمكنني أن أفعل هنا؟", ToDo),
            ("شكرًا جزيلًا", Thanks),
            ("مع السلامة", Goodbye),
            ("أين أقرب مكتبة؟", Question::Way(Some(Goal::Library))),
            ("مرحبا، كيف أصل إلى البنك؟", Question::Way(Some(Goal::Bank))),
            ("أنا جائع", Question::Way(Some(Goal::Food))),
            ("أين مركز الشرطة", Question::Way(Some(Goal::Police))),
            ("أنا تائه", Question::Way(None)),
        ] {
            assert_eq!(understand(text), Some(asked), "{text}");
        }
        for text in [
            "",
            "???",
            "colourless green ideas",
            "xyzzy",
            "shipment",
            "بطيخ أزرق",
        ] {
            assert_eq!(understand(text), None, "{text}");
        }
    }

    #[test]
    fn every_phrase_asks_what_it_stands_for() {
        for (asked, phrases) in PHRASES.iter().chain(ARABIC_PHRASES) {
            for phrase in *phrases {
                let text = phrase.trim_end_matches('*');
                assert_eq!(plain_words(text).trim(), text);
                assert_eq!(understand(text), Some(*asked), "{phrase}");
            }
        }
        let in_arabic = ARABIC_GOALS.iter().map(|entry| (entry, "أين"));
        let asked = GOALS.iter().map(|entry| (entry, "where is"));
        for ((goal, phrases), where_is) in asked.chain(in_arabic) {
            for phrase in *phrases {
                let text = format!("{where_is} {}", phrase.trim_end_matches('*'));
                assert_eq!(
                    understand(&text),
                    Some(Question::Way(Some(*goal))),
                    "{text}"
                );
            }
        }
    }
}
