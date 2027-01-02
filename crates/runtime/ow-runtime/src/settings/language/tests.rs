use super::*;
use std::collections::HashSet;

fn spanish(text: &str) -> String {
    Language::Spanish.line(text)
}

#[test]
fn a_line_is_said_whole_or_a_part_at_a_time() {
    for (text, said) in [
        ("Press E to talk to Ana", "Pulsa E para hablar con Ana"),
        ("Tap Use to talk to Ana", "Toca Usar para hablar con Ana"),
        (
            "Press the left stick to jump out",
            "Pulsa la palanca izquierda para saltar",
        ),
        (
            "This is someone's car. Its alarm goes off. C with E stops it.",
            "Este auto es de alguien. Salta su alarma. C con E la detiene.",
        ),
        (
            "Press E to go up on the line to Ana",
            "Pulsa E para subir por el cable hasta Ana",
        ),
        (
            "2 Dark ground behind text: off",
            "2 Fondo oscuro tras el texto: no",
        ),
        ("2 Sun hat: off.", "2 Sombrero: fuera."),
        (
            "12:36  partly cloudy, 22 C",
            "12:36  parcialmente nublado, 22 C",
        ),
        ("1 How are you?", "1 ¿Cómo estás?"),
        ("> 2 Sound", "> 2 Sonido"),
        (
            "You ran into a car. Fine: $75.00. Once more, and the police will come.",
            "Has chocado con un auto. Multa: $75.00. Otra vez, y vendrá la policía.",
        ),
        (
            "An officer stopped you for pushing people. Penalty: $300.00. They take you to the station.",
            "Un agente te ha detenido por empujar a la gente. Sanción: $300.00. Te llevan a la comisaría.",
        ),
        (
            "You are badly hurt. Wait for help, or press E to wake in a hospital",
            "Estás malherido. Espera ayuda o pulsa E para despertar en un hospital",
        ),
        (
            "You were brought to General Hospital. The bill is $250.00.",
            "Has despertado en General Hospital. La cuenta es de $250.00.",
        ),
        (
            "Clear, 18 °C, wind 3 m/s from the south-west",
            "Despejado, 18 °C, viento 3 m/s del suroeste",
        ),
        (
            "[dog barking, to the left]",
            "[ladrido de perro, a la izquierda]",
        ),
        ("Cup of coffee: sold out", "Taza de café: agotado"),
        (
            "Missing: hood, front bumper, left mirror and 3 more. Loose: right door",
            "Falta: capó, parachoques delantero, espejo izquierdo y 3 más. Suelto: puerta derecha",
        ),
        (
            "Missing: outboard motor. Press 2 to mend it for $40.00 (you cannot pay), 3 to fill it up, E to get out",
            "Falta: motor fueraborda. Pulsa 2 para repararlo por $40.00 (no te alcanza), 3 para llenar el depósito, E para bajar",
        ),
        (
            "It is damaged. Press 2 to mend it for $40.00, E to get off",
            "Está dañado. Pulsa 2 para repararlo por $40.00, E para bajar",
        ),
        (
            "40 km/h   gear 3   2100 rpm",
            "40 km/h   marcha 3   2100 rpm",
        ),
        (
            "Ana: You again. Stay back.",
            "Ana: Tú otra vez. No te acerques.",
        ),
        (
            "Busy. I'm on my way to class.",
            "Con mucho que hacer. Voy a clase.",
        ),
        (
            "Hello! How's it going? The Coral Cafe. It's 40 metres north of here.",
            "¡Hola! ¿Qué tal? The Coral Cafe. Está a 40 metros al norte de aquí.",
        ),
        (
            "Par 4, stroke 2. The flag: 131 m, 12° to your left. Five iron, 80% power. Press Q to swing",
            "Par 4, golpe 2. La bandera: 131 m, 12° a tu izquierda. Hierro 5, 80% de fuerza. Pulsa Q para hacer el swing",
        ),
        (
            "In the hole in 4: a birdie. After 2 holes: 1 under par.",
            "En el hoyo en 4: un birdie. Tras 2 hoyos: 1 bajo el par.",
        ),
        (
            "On the fairway, 131 m from the flag.",
            "En la calle, a 131 m de la bandera.",
        ),
        (
            "[##--]. Press Q to hit the ball",
            "[##--]. Pulsa Q para golpear la bola",
        ),
    ] {
        assert_eq!(spanish(text), said);
    }
}

#[test]
fn rescues_are_told() {
    for (text, said) in [
        (
            "Someone is stuck on the cliff, 120 m to the north-west.",
            "Alguien está atrapado en el acantilado, a 120 m al noroeste.",
        ),
        (
            "\"Stay where you are. We are sending somebody.\"",
            "\"Quédate donde estás. Enviamos a alguien.\"",
        ),
        (
            "A rescue helicopter is on its way from Van Nuys.",
            "Un helicóptero de rescate está en camino desde Van Nuys.",
        ),
        (
            "They are safe. \"Thank you. I thought nobody would come.\"",
            "Está a salvo. \"Gracias. Creía que no vendría nadie.\"",
        ),
        (
            "The helicopter is 240 m away. Stay where you are",
            "El helicóptero está a 240 m. Quédate donde estás",
        ),
        (
            "7 Call for a rescue crew",
            "7 Llamar a un equipo de rescate",
        ),
        (
            "Swim to the beach, or press E to let go",
            "Nada hasta la playa, o pulsa E para soltar",
        ),
    ] {
        assert_eq!(spanish(text), said);
    }
}

#[test]
fn ladders_games_on_fields_and_buses_to_a_place_are_told() {
    for (text, said) in [
        (
            "Someone is locked out on a roof, 120 m to the north-west.",
            "Alguien se ha quedado encerrado en una azotea, a 120 m al noroeste.",
        ),
        (
            "A fire engine with a ladder is on its way from Fire Station 1.",
            "Un camión de bomberos con escalera está en camino desde Parque de bomberos 1.",
        ),
        (
            "You 7, them 14. Q throws to whoever you look at, or run",
            "Tú 7, ellos 14. Q lanza a quien mires, o corre",
        ),
        ("They are coming up for you now.", "Ahora suben a por ti."),
        (
            "Ada is home from the race, 12th in 9:05.",
            "Ada ha vuelto de la carrera: 12th en 9:05.",
        ),
        (
            "In a row: 6. Fetch the ball",
            "Seguidas: 6. Ve por la pelota",
        ),
        (
            "City Hall: 2.3 km, about 28 min on foot\nOr bus 2 to Westwood from Main & 2nd, \
             120 m north\nGet off at Main & 30th: about 14 min",
            "City Hall: 2.3 km, unos 28 min a pie\nO toma el autobús 2 a Westwood desde Main & \
             2nd, a 120 m hacia el norte\nBaja en Main & 30th: unos 14 min",
        ),
        (
            "Or tram to Sepulveda from here\nGet off near City Hall: about 9 min",
            "O toma el tranvía a Sepulveda desde aquí\nBaja cerca de City Hall: unos 9 min",
        ),
    ] {
        assert_eq!(spanish(text), said);
    }
}

#[test]
fn work_in_shops_is_told() {
    for (text, said) in [
        (
            "Rosa: Cup of coffee x2, Bag of fruit and Sandwich, please.",
            "Rosa: Taza de café x2, Bolsa de fruta y Sándwich, por favor.",
        ),
        (
            "That is not it. Rosa: Sandwich, please.",
            "No es eso. Rosa: Sándwich, por favor.",
        ),
        (
            "Order for Rosa: 240 m north. Press E to get out",
            "Pedido para Rosa: 240 m al norte. Pulsa E para bajar",
        ),
        (
            "Rosa: That was quick! Here is $9.80. That was the last order.",
            "Rosa: ¡Qué rápido! Aquí tienes $9.80. Era el último pedido.",
        ),
        (
            "Press E to hand Rosa the order",
            "Pulsa E para dar el pedido a Rosa",
        ),
        (
            "Wen: 2 orders. Be quick, and there is a tip in each.",
            "Wen: 2 pedidos. Date prisa y habrá propina en cada uno.",
        ),
        (
            "Rosa: Thank you, and $1.00 for you.",
            "Rosa: Gracias, y $1.00 para ti.",
        ),
        (
            "Bottle of water: $1.40, today's offer",
            "Botella de agua: $1.40, oferta de hoy",
        ),
        (
            "Quiet Wave Pantry, your shop. You have $12.00.",
            "Quiet Wave Pantry, tu tienda. Tienes $12.00.",
        ),
        (
            "3 Buy the shop: $2920.00 (you cannot pay)",
            "3 Comprar la tienda: $2920.00 (no te alcanza)",
        ),
        (
            "Serving at Quiet Wave Pantry: customer 2 of 6, $4.50 made",
            "Atendiendo en Quiet Wave Pantry: cliente 2 de 6, $4.50 ganados",
        ),
    ] {
        assert_eq!(spanish(text), said);
    }
}

#[test]
fn what_friends_do_together_is_told() {
    for (text, said) in [
        ("Press E to ride with Ada", "Pulsa E para ir con Ada"),
        (
            "Hand Bo something. You have $30.00.",
            "Darle algo a Bo. Tienes $30.00.",
        ),
        (
            "3 Bottle of water, 2 of them",
            "3 Botella de agua, 2 unidades",
        ),
        (
            "Ada hands you this: Bottle of water",
            "Ada te da esto: Botella de agua",
        ),
        (
            "Bo brought an order. Your share is $3.25.",
            "Bo ha entregado un pedido. Tu parte es $3.25.",
        ),
        (
            "Ada is badly hurt. Stand beside them to help.",
            "Ada necesita ayuda: está muy mal. Ponte a su lado para ayudar.",
        ),
        (
            "You help Ada bring orders, and share what is paid.",
            "Ayudas a Ada a repartir pedidos y se reparten lo que pagan.",
        ),
    ] {
        assert_eq!(spanish(text), said, "{text}");
    }
}

#[test]
fn a_game_of_chess_is_told() {
    for (line, said) in [
        ("Ines: pawn e2 to e4", "Ines: peón de e2 a e4"),
        (
            "Ines: queen d1 takes d8. Check!",
            "Ines: dama de d1 toma d8. ¡Jaque!",
        ),
        (
            "Player: pawn b7 takes a8, now a queen. Checkmate!",
            "Jugador: peón de b7 toma a8, ahora es una dama. ¡Jaque mate!",
        ),
        (
            "Chess with Ines. You have the white pieces",
            "Ajedrez con Ines. Llevas las blancas",
        ),
        (
            "Your move. Which column is the piece in: 1 to 8 for a to h",
            "Te toca. ¿En qué columna está la pieza?: de 1 a 8, de la a a la h",
        ),
        (
            "From e2. To which column: 1 to 8, or 9 to pick again",
            "Desde e2. ¿A qué columna?: de 1 a 8, o 9 para elegir de nuevo",
        ),
        ("  r n b q k b n r  8", "  r n b q k b n r  8"),
    ] {
        assert_eq!(spanish(line), said);
    }
}

#[test]
fn what_the_book_does_not_have_stays_as_it_is() {
    for text in [
        "",
        "12:30",
        "The Lucky Kitchen",
        "Pacific Tool and Supply",
        "Something nobody ever wrote down",
        "¿Cómo estás?",
    ] {
        assert_eq!(spanish(text), text);
    }
    assert_eq!(Language::English.line("Sound"), "Sound");
}

/// The phrases of a book, each with how it is said.
fn phrases(book: &str) -> impl Iterator<Item = (&str, &str)> {
    book.lines()
        .filter(|line| !line.is_empty() && !line.starts_with(['#', '~']))
        .map(|line| line.split_once(" = ").expect(line))
}

#[test]
fn every_phrase_is_there_once_and_can_be_reached() {
    for (language, book) in [(Language::Spanish, SPANISH), (Language::Arabic, ARABIC)] {
        let mut seen = HashSet::new();
        let mut wrong = Vec::new();
        for (phrase, said) in phrases(book) {
            assert!(seen.insert(phrase), "twice: {phrase}");
            let gaps = phrase.matches(GAP).count();
            assert_eq!(gaps, said.matches(GAP).count(), "gaps of {phrase}");
            let parts: Vec<String> = (1..=gaps).map(|gap| (gap * 11).to_string()).collect();
            let (is, should) = (language.line(&fitted(phrase, &parts)), fitted(said, &parts));
            if is != should {
                wrong.push(format!("{phrase}: {is:?}, not {should:?}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        assert!(seen.len() > 700, "{} phrases", seen.len());
    }
}

#[test]
fn every_book_has_what_the_others_have() {
    let phrases_of = |book| {
        phrases(book)
            .map(|(phrase, _)| phrase)
            .collect::<HashSet<_>>()
    };
    let (spanish, arabic) = (phrases_of(SPANISH), phrases_of(ARABIC));
    let missing: Vec<_> = spanish.symmetric_difference(&arabic).collect();
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn every_line_of_the_settings_is_in_every_book() {
    use crate::devices::InHand;
    use crate::settings::{Menu, Settings};
    use ow_port_platform::Key;
    let digits = [
        Key::Digit1,
        Key::Digit2,
        Key::Digit3,
        Key::Digit4,
        Key::Digit5,
        Key::Digit6,
        Key::Digit7,
    ];
    let mut ways: Vec<Vec<Key>> = vec![Vec::new()];
    ways.extend(digits[..4].iter().map(|digit| vec![*digit]));
    for page in [digits[0], digits[1], digits[3], Key::Digit8, Key::Digit9] {
        ways.push(vec![Key::Digit3, page]);
    }
    ways.push(vec![Key::Digit3, Key::Digit4, Key::Digit7]);
    ways.push(vec![Key::Digit3, Key::Digit4, Key::Digit8]);
    ways.push(vec![Key::Digit1, Key::Digit9]);
    // Every curve and every use of tilting.
    for more in 0..4 {
        let sticks = [Key::Digit3, Key::Digit4, Key::Digit3].into_iter();
        ways.push(sticks.chain([Key::Digit5].repeat(more)).collect());
        let touch = [Key::Digit3, Key::Digit2].into_iter();
        ways.push(touch.chain([Key::Digit4].repeat(more)).collect());
    }
    // The physics, as each of its choices reads one after the other.
    for (choice, times) in [(Key::Digit1, 3), (Key::Digit2, 5), (Key::Digit3, 1)] {
        for more in 0..times {
            let mut way = vec![Key::Digit3, Key::Digit8, Key::Digit8];
            way.extend([choice].repeat(more + 1));
            ways.push(way);
        }
    }
    for more in 0..3 {
        let mut way = vec![Key::Digit3, Key::Digit4, Key::Digit1];
        way.extend([Key::Digit6].repeat(more));
        ways.push(way.clone());
        way.push(Key::Digit1);
        ways.push(way);
    }
    for more in 0..5 {
        let mut way = vec![Key::Digit4];
        way.extend([Key::Digit6].repeat(more));
        ways.push(way);
    }
    // Named the same by everyone.
    let same = |line: &str| line.contains("English") || line.contains("Shift");
    for language in [Language::Spanish, Language::Arabic] {
        // With a gamepad and a phone in the hand, and without.
        let held = InHand {
            make: Some(7),
            away: Some((0.04, 0.02)),
            can_tilt: true,
            lean_deg: Some(12.0),
        };
        let asked = InHand {
            can_tilt: true,
            ..InHand::default()
        };
        let hands = [InHand::default(), asked, held];
        for (way, in_hand) in ways.iter().flat_map(|way| hands.map(|hand| (way, hand))) {
            let (mut menu, mut settings) = (Menu::new(), Settings::default());
            menu.know(in_hand);
            for key in way {
                menu.press(*key, &mut settings);
            }
            for line in menu.lines(&settings) {
                assert!(
                    language.line(&line) != line || same(&line),
                    "{language:?}: {line}"
                );
            }
        }
    }
}

#[test]
fn arabic_keeps_numbers_and_names_and_is_laid_out_from_the_right() {
    let arabic = |text: &str| Language::Arabic.line(text);
    assert_eq!(arabic("1 Text size: 120%"), "1 حجم النص: 120%");
    assert_eq!(arabic("12:00  clear, 23 C"), "12:00  صاف، 23°م");
    assert_eq!(arabic("Press E to talk to Ana"), "اضغط E للتحدث مع Ana");
    assert_eq!(
        arabic("Tap Use to talk to Ana"),
        "المس استخدم للتحدث مع Ana"
    );
    assert_eq!(arabic("The Lucky Kitchen"), "The Lucky Kitchen");
    for language in Language::ALL {
        assert_eq!(language.is_from_the_right(), language == Language::Arabic);
    }
}

#[test]
fn a_language_is_known_by_its_tag() {
    assert_eq!(Language::of_tag("es-MX"), Some(Language::Spanish));
    assert_eq!(Language::of_tag("en_US.UTF-8"), Some(Language::English));
    assert_eq!(Language::of_tag("tlh"), None);
    for language in Language::ALL {
        assert_eq!(Language::of_tag(language.tag()), Some(language));
        assert!(Language::ALL.contains(&language.next()));
    }
}

#[test]
fn an_interpreter_changes_its_language_when_told() {
    let mut interpreter = Interpreter::default();
    let mut line = "Sound".to_owned();
    interpreter.turn(&mut line);
    assert_eq!(line, "Sound");
    interpreter.speak(Language::Spanish, &Phrasebooks::default());
    for _ in 0..2 {
        let mut line = "Sound".to_owned();
        interpreter.turn(&mut line);
        assert_eq!(line, "Sonido");
    }
    let mut label = [PlacedWidget {
        anchor: ow_port_ui::Anchor::Center,
        offset_px: [0.0; 2],
        widget: Widget::Progress {
            fraction: 1.0,
            label: "Health".to_owned(),
        },
    }];
    let mut button = [PlacedWidget {
        anchor: ow_port_ui::Anchor::TopLeft,
        offset_px: [100.0; 2],
        widget: Widget::Text {
            text: "Phone".to_owned(),
            size_px: 15.0,
            color: [1.0; 4],
        },
    }];
    let middle = |button: &PlacedWidget| match &button.widget {
        Widget::Text { text, size_px, .. } => {
            button.offset_px[0] + text_width_px(text, *size_px) * 0.5
        }
        _ => f32::NAN,
    };
    let was = middle(&button[0]);
    interpreter.label(&mut button);
    assert!((middle(&button[0]) - was).abs() < 0.01);
    assert!(
        matches!(&button[0].widget, Widget::Text { text, size_px, .. }
        if text == "Teléfono" && *size_px < 15.0)
    );
    interpreter.reword(label.iter_mut());
    assert!(matches!(&label[0].widget, Widget::Progress { label, .. } if label == "Salud"));
}

#[test]
fn the_maker_of_challenges_speaks_it() {
    for (line, said) in [
        (
            "1 Place 3 is here, 40 m from the last",
            "1 El lugar 3 está aquí, a 40 m del anterior",
        ),
        ("1 place, 100 m, on foot", "1 lugar, 100 m, a pie"),
        ("4 places, 240 m, bicycle", "4 lugares, 240 m, bicicleta"),
        ("3 Vehicle: none", "3 Vehículo: ninguno"),
        (
            "2 Pier dash, by Bo: 0:31 by Cy",
            "2 Pier dash, de Bo: 0:31 de Cy",
        ),
        ("My challenge 2", "Mi reto 2"),
        ("On to place 1 of 3.", "Sigue al lugar 1 de 3."),
        (
            "gold 0:31, silver 0:39, bronze 0:52",
            "oro 0:31, plata 0:39, bronce 0:52",
        ),
    ] {
        assert_eq!(spanish(line), said);
    }
}

#[test]
fn a_world_adds_what_its_places_and_missions_say() {
    let books = Phrasebooks::default().with(
        Language::Spanish,
        "The lost kite = La cometa perdida\nWhere did it come down? = ¿Dónde cayó?\n",
    );
    for (text, said) in [
        ("8 Jobs", "8 Encargos"),
        (
            "Uma Reyes: Where did it come down?",
            "Uma Reyes: ¿Dónde cayó?",
        ),
        (
            "1 The lost kite: done, do it again",
            "1 La cometa perdida: hecho, repetir",
        ),
        (
            "You are on this: The lost kite",
            "Estás en esto: La cometa perdida",
        ),
        (
            "Press E to pick up the ring",
            "Pulsa E para recoger: anillo",
        ),
        ("You hurt Uma Reyes.", "Has hecho daño a Uma Reyes."),
        (
            "A marker shows where Uma Reyes is.",
            "Una marca muestra dónde está Uma Reyes.",
        ),
    ] {
        assert_eq!(books.line(Language::Spanish, text), said);
    }
    assert_eq!(spanish("The lost kite"), "The lost kite");
    assert_eq!(
        books.line(Language::Arabic, "The lost kite"),
        "The lost kite"
    );
    // Whoever reads by other books from now on reads by them at once.
    let mut interpreter = Interpreter::default();
    for (books, said) in [
        (&Phrasebooks::default(), "The lost kite"),
        (&books, "La cometa perdida"),
    ] {
        interpreter.speak(Language::Spanish, books);
        let mut line = "The lost kite".to_owned();
        interpreter.turn(&mut line);
        assert_eq!(line, said);
    }
}

/// Chooses every kind of what is on a page and reads the lines each time.
fn every_look(
    menu: &mut crate::settings::Menu,
    settings: &mut crate::settings::Settings,
    known: &dyn Fn(&str),
) {
    use ow_port_platform::Key;
    for key in [
        Key::Digit1,
        Key::Digit2,
        Key::Digit3,
        Key::Digit4,
        Key::Digit5,
        Key::Digit6,
        Key::Digit7,
    ] {
        for _ in 0..12 {
            menu.lines(settings).iter().for_each(|line| known(line));
            menu.press(key, settings);
        }
    }
}

#[test]
fn the_menu_and_all_that_can_be_done_are_in_every_book() {
    use crate::doable::{doable, hint};
    use crate::settings::{Menu, Settings, Whereabouts};
    use crate::{DoorStands, Pressed};
    use ow_port_platform::Key;
    use ow_session::PlayerActivity;
    for language in [Language::Spanish, Language::Arabic] {
        let known = |line: &str| {
            assert_ne!(language.line(line), line, "{language:?}");
        };
        let name = |key: Key| Some(key.words().to_owned());
        for activity in PlayerActivity::ALL.iter().copied() {
            // Without the names of controls, which may be the same everywhere.
            let (title, _) = doable(activity, &name);
            known(title);
            for one in doable(activity, &name).1 {
                known(one.words.split(": ").next().unwrap());
                known(&one.words);
            }
            let hint = hint(activity, &name, &|_| true);
            for part in hint.split(". ").filter(|part| !part.is_empty()) {
                known(part);
                assert!(!language.line(&hint).contains(part), "{hint}");
            }
        }
        let saved = crate::StoredGame {
            slot: crate::SaveSlot::Apart(1),
            world_seconds: 0.0,
            at_rad: (0.0, 0.0),
            money_cents: 0,
        };
        for (plays, door) in [(true, DoorStands::Inside), (false, DoorStands::Outside)] {
            let whereabouts = Whereabouts {
                plays,
                door,
                saved: vec![(saved, "Kept apart: 14 May, 15:20, Venice".to_owned())],
                ..Whereabouts::default()
            };
            let mut settings = Settings::default();
            let mut menu = Menu::new().at_game(whereabouts);
            menu.lines(&settings).iter().for_each(|line| known(line));
            if plays {
                let more = menu.press(Key::Digit9, &mut settings);
                assert_eq!(more, Pressed::Open);
                menu.lines(&settings).iter().for_each(|line| known(line));
            }
            // The saved games and one of them.
            let keys = if plays {
                [Key::Digit4, Key::Digit2]
            } else {
                [Key::Digit5, Key::Digit1]
            };
            for key in keys {
                let further = menu.press(key, &mut settings);
                assert_eq!(further, Pressed::Open);
                menu.lines(&settings).iter().for_each(|line| known(line));
            }
            if !plays {
                continue;
            }
            // How they look, with every kind of everything, page after page.
            for key in [Key::Digit0, Key::Digit0, Key::Digit1] {
                menu.press(key, &mut settings);
            }
            assert!(menu.shows_look());
            for next in [Key::Digit9, Key::Digit8] {
                every_look(&mut menu, &mut settings, &known);
                menu.press(next, &mut settings);
            }
            every_look(&mut menu, &mut settings, &known);
        }
    }
}

#[test]
fn the_first_hour_is_in_every_book() {
    use crate::devices::Device;
    use crate::first_steps::FirstStep;
    use crate::settings::{Menu, Settings, Stands, Todo, Whereabouts};
    use ow_port_platform::Key;
    use ow_session::PlayerActivity;
    for language in [Language::Spanish, Language::Arabic] {
        let known = |line: &str| {
            assert_ne!(language.line(line), line, "{language:?}");
        };
        let name = |_: Key| Some("7".to_owned());
        for step in FirstStep::ALL {
            for device in [Device::Keyboard, Device::Gamepad, Device::Touch] {
                for activity in [
                    PlayerActivity::OnFoot,
                    PlayerActivity::Driving,
                    PlayerActivity::Jetpack,
                ] {
                    for left_handed in [true, false] {
                        let words = step.words(activity, device, left_handed, &name);
                        let said = language.line(&words);
                        for part in words.split(". ").flat_map(|part| part.split(": ")) {
                            assert!(part == "7" || !said.contains(part), "{words} is {said}");
                        }
                    }
                }
            }
        }
        for (plays, steps) in [
            (true, Stands::On),
            (true, Stands::Off),
            (false, Stands::Off),
        ] {
            let at = Whereabouts {
                plays,
                todo: Todo {
                    practice: None,
                    steps,
                    ..Todo::default()
                },
                ..Whereabouts::default()
            };
            let mut settings = Settings::default();
            let menu = Menu::new().at_welcome(at.clone());
            menu.lines(&settings).iter().for_each(|line| known(line));
            let mut menu = Menu::new().at_game(at);
            if plays {
                menu.press(Key::Digit6, &mut settings);
                menu.lines(&settings).iter().for_each(|line| known(line));
                menu.press(Key::Digit1, &mut settings);
                menu.lines(&settings).iter().for_each(|line| known(line));
            }
        }
        known("You are in the world. Menu: Escape");
        known("1 Go on: 14 May, 15:20, Venice");
        known("You know your way now. The menu has things to do and how to play");
        known("Venice. Things to do here: 7");
        known("In other parts of the city");
        known("Choose where to go");
        known("2 More about it in the handbook");
        known("Farther parts");
    }
}

#[test]
fn the_handbook_and_the_ways_to_find_a_place_are_in_every_book() {
    use crate::earth::{OutingKind, PlaceSort};
    use crate::settings::{Menu, Settings, Todo, Whereabouts};
    use ow_port_platform::Key;
    use ow_session::PlayerActivity;
    // No key by its name, so that only the words are left to be looked up.
    let themes = crate::handbook::handbook(PlayerActivity::OnFoot, &|_, _| Some("7".to_owned()));
    let mut phrases: Vec<String> = Vec::new();
    for theme in &themes {
        phrases.push(theme.title.clone());
        for topic in &theme.topics {
            phrases.push(topic.title.clone());
            let words = topic.lines.iter();
            phrases.extend(words.map(|line| line.trim_end_matches(": 7").to_owned()));
        }
    }
    phrases.extend(OutingKind::ALL.iter().map(|it| it.words().to_owned()));
    phrases.extend(PlaceSort::ALL.iter().map(|it| it.words().to_owned()));
    phrases.extend(
        [
            "What was found",
            "Type a name, or what you need, such as food or fuel",
            "Nothing has that name",
            "Enter leads there, the arrows choose, Escape closes",
            "Find goes on to what was found",
        ]
        .map(str::to_owned),
    );
    let mut menu = Menu::new().at_places(Whereabouts {
        plays: true,
        todo: Todo {
            led_to: Some("7".to_owned()),
            ..Todo::default()
        },
        ..Whereabouts::default()
    });
    phrases.extend(menu.lines(&Settings::default()));
    assert_eq!(
        menu.press(Key::Digit2, &mut Settings::default()),
        crate::settings::Pressed::NoWay
    );
    for language in [Language::Spanish, Language::Arabic] {
        let missing: Vec<&String> = phrases
            .iter()
            .filter(|phrase| {
                let bare = phrase.trim_start_matches(|it: char| it.is_ascii_digit() || it == ' ');
                let said = language.line(phrase);
                said == **phrase || language.whole_phrase(bare).is_none() && said.contains(bare)
            })
            .collect();
        assert!(missing.is_empty(), "{language:?}: {missing:#?}");
    }
    assert_eq!(
        Language::Spanish.line("How to play: Jetpack"),
        "Cómo se juega: Mochila propulsora"
    );
}

#[test]
fn whoever_stands_by_a_quarrel_reads_what_to_press_after_what_is_said() {
    for line in ow_agents::Quarrel::all_lines() {
        let told = format!("Ana: {line} Press E to step in between them");
        let said = spanish(&told);
        assert!(
            said.ends_with("Pulsa E para ponerte entre los dos"),
            "{said}"
        );
        let line = line.trim_end_matches('.');
        assert!(!said.contains(line), "{told} is {said}");
    }
}

#[test]
fn what_was_done_is_in_every_book() {
    use crate::settings::{Menu, Settings};
    use ow_port_platform::Key;
    let mut settings = Settings::default();
    settings.deeds.on_foot_m = 300_000;
    let mut menu = Menu::new().at_game(crate::settings::Whereabouts {
        plays: true,
        ..Default::default()
    });
    menu.press(Key::Digit6, &mut settings);
    menu.press(Key::Digit4, &mut settings);
    let mut lines = menu.lines(&settings);
    menu.press(Key::Digit1, &mut settings);
    lines.extend(menu.lines(&settings));
    let goals = settings.deeds.goals().into_iter();
    lines.extend(goals.map(|goal| {
        let words = goal.split(": ").next().unwrap_or_default().to_owned();
        format!("Milestone: {words}")
    }));
    settings.deeds.challenges = 2;
    lines.extend(settings.deeds.goals());
    for language in [Language::Spanish, Language::Arabic] {
        for line in &lines {
            let said = language.line(line);
            for part in line.split(": ") {
                let words = part
                    .trim_start_matches(|it: char| it.is_ascii_digit() || it == ' ' || it == '.');
                let is_word = words.len() > 5
                    && !words.contains('$')
                    && !words.starts_with("h ")
                    && words.contains(' ');
                assert!(!is_word || !said.contains(words), "{line} is {said}");
            }
            assert!(said != *line, "{language:?}: {line}");
        }
    }
}

#[test]
fn lines_axes_and_the_dogs_ball_are_told() {
    for (text, said) in [
        (
            "Line launcher. R hooks one end of a line where you look",
            "Lanzacabos. R engancha un extremo de un cabo donde miras",
        ),
        (
            "Line launcher: 2 out. Q takes them in. C with R lets them go",
            "Lanzacabos: 2 tendidos. Q los recoge. C con R los suelta",
        ),
        (
            "Nothing to hook there within 80 m.",
            "Nada que enganchar ahí a menos de 80 m.",
        ),
        (
            "That is too far from the other end. A line is 80 m.",
            "Está demasiado lejos del otro extremo. Un cabo mide 80 m.",
        ),
        (
            "The tree is down, and there are 2 pieces of lumber in it.",
            "El árbol ha caído y deja 2 piezas de madera.",
        ),
        (
            "Biscuit brings your ball back. Throw it again!",
            "Biscuit te trae la pelota. ¡Lánzala otra vez!",
        ),
        (
            "Axe: in your hand. R swings it, and by a tree it fells it.",
            "Hacha: en la mano. R da un golpe, y junto a un árbol lo tala.",
        ),
    ] {
        assert_eq!(spanish(text), said);
    }
}

#[test]
fn balloons_thrusters_and_waterspouts_are_told() {
    for (text, said) in [
        (
            "Line launcher. R hooks a line where you look. Q with C: balloons and thrusters",
            "Lanzacabos. R engancha un cabo donde miras. Q con C: globos y propulsores",
        ),
        (
            "Line launcher: 2 balloons out. R hangs one. Press Q to fill them. C with Q for more",
            "Lanzacabos: 2 globos puestos. R cuelga uno. Pulsa Q para inflarlos. C con Q para más",
        ),
        (
            "3 balloons, 1 thruster out",
            "3 globos y 1 propulsor puestos",
        ),
        (
            "3 Balloon strength: 2 of 5",
            "3 Fuerza de los globos: 2 de 5",
        ),
        (
            "Your thrusters fire in 3 seconds.",
            "Tus propulsores se encienden en 3 segundos.",
        ),
        (
            "Weather warning: a waterspout over the sea, 2.1 km to the south-west",
            "Aviso del tiempo: una tromba marina, a 2.1 km al suroeste",
        ),
        (
            "The waterspout is close. Get away from it, and off the water",
            "La tromba marina está cerca. Aléjate de ella y sal del agua",
        ),
    ] {
        assert_eq!(spanish(text), said);
        assert_ne!(Language::Arabic.line(text), text);
    }
}

#[test]
fn pets_are_told_of() {
    for (text, said) in [
        ("Press E to see to Miso", "Pulsa E para atender a Miso"),
        (
            "A cat. It may be yours for a pet treat.",
            "Un gato. Puede ser tuyo por un premio para mascotas.",
        ),
        ("Ollie, your cat", "Ollie, tu gato"),
        ("3 Give it a treat (9 left)", "3 Darle un premio (quedan 9)"),
        ("6 Yes, give it away", "6 Sí, regalarlo"),
        (
            "The rabbit is yours. Its name is Radish.",
            "El conejo es tuyo. Se llama Radish.",
        ),
        ("Its name is Radish now.", "Ahora se llama Radish."),
        (
            "You whistle, and your pets come.",
            "Silbas y vienen tus mascotas.",
        ),
        (
            "Do you want to give Kiwi away for good?",
            "¿Quieres regalar a Kiwi para siempre?",
        ),
        (
            "The cat eats it and rubs against your legs. It is yours: Ollie.",
            "El gato se lo come y se frota contra tus piernas. Es tuyo: Ollie.",
        ),
        ("Miso stays.", "Miso se queda."),
    ] {
        assert_eq!(spanish(text), said);
    }
}

#[test]
fn building_a_place_is_in_every_book() {
    use crate::earth::builder_words;
    let own = [
        "My place 2: 3 things, 1 person",
        "3 Camp: 1 thing, 2 people",
        "12 things. 210 m away",
        "1 thing. 2.4 km away",
        "A flag on a pole, 125%, 0.50 m up",
        "Camp is with your places",
        "My place is up for everybody here",
        "My place is not up any more",
        "That file holds no place that reads: line 3: x",
        "Hello! Nice to see you here.",
        "They say: Hello",
        "Camp: 3 things, 1 person, 2 taken from the map",
        "Camp: 1 thing, 2 taken from the map",
        "Taken from the map",
        "2 Taken from the map: 5",
        "1 Put back: Street light, 24 m away",
        "3 Put back everything",
        "Only those who use this place are without it",
        "Take it in your hands first",
        "What the map has keeps its size and its colours",
        "A hedge can be taken away, but not moved",
        "There is nothing to take there",
        "The place changes more of the map than this server lets players change",
        "Street light, 0.50 m up",
    ];
    let of_the_map = ow_built::TakenKind::every().map(ow_built::TakenKind::name);
    let trees = ow_built::TreeSpecies::ALL.iter().map(|tree| tree.name());
    let fences = ow_built::BarrierKind::ALL.iter().map(|fence| fence.name());
    let of_the_map: Vec<String> = (of_the_map.chain(trees).chain(fences))
        .map(crate::play::building::capital)
        .collect();
    let of_the_core = [
        ow_mods::LayoutError::ManyChanges,
        ow_mods::LayoutError::ManyThings,
        ow_mods::LayoutError::ManyPeople,
        ow_mods::LayoutError::ManyPieces,
        ow_mods::LayoutError::NoModel,
        ow_mods::LayoutError::HoldsMore,
    ];
    let kit = ow_mods::kit().iter();
    let kit = kit.flat_map(|theme| {
        let groups = theme.groups.iter().map(|group| group.title);
        let models = theme.models().map(|model| model.about);
        std::iter::once(theme.title).chain(groups).chain(models)
    });
    let lines: Vec<String> = (own.into_iter())
        .chain(of_the_core.map(ow_mods::LayoutError::words))
        .chain(kit)
        .map(str::to_owned)
        .chain(of_the_map)
        .chain(builder_words())
        .collect();
    let mut missing = Vec::new();
    for language in [Language::Spanish, Language::Arabic] {
        for line in &lines {
            let said = language.line(line);
            // What is left of the English shows as one of its little words.
            let left = [" the ", " it ", " and ", " to ", "s it"];
            if said == *line || left.iter().any(|word| said.contains(word)) {
                missing.push((line.clone(), said));
            }
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}

#[test]
fn the_games_on_the_pier_are_told() {
    for (line, said) in [
        (
            "Milk bottles. Press E to play for $5.00",
            "Botellas de leche. Pulsa E para jugar por $5.00",
        ),
        (
            "Balls left: 2. Bottles down: 4. Press Q to throw",
            "Bolas restantes: 2. Botellas derribadas: 4. Pulsa Q para lanzar",
        ),
        (
            "[####-----|----]. Press Q to let go at the line",
            "[####-----|----]. Pulsa Q para soltar en la línea",
        ),
        (
            "[####-----------]. Press Q to let go: more power reaches farther",
            "[####-----------]. Pulsa Q para soltar: con más fuerza llega más lejos",
        ),
        (
            "Points: 7. The best here: 12. Press Q to play again for $1.00. Press E to leave",
            "Puntos: 7. El récord aquí: 12. Pulsa Q para volver a jugar por $1.00. Pulsa E para dejarlo",
        ),
        (
            "Walk to choose a hole. Press Q to strike, or 1 to 9 for a hole",
            "Camina para elegir un agujero. Pulsa Q para golpear, o de 1 a 9 para un agujero",
        ),
        (
            "You won. Toy robot: yours",
            "Has ganado. Robot de juguete: ahora es tuyo",
        ),
        (
            "Giant bear: you need 300 tickets. You have 12 tickets",
            "Oso gigante: necesitas 300 boletos. Tienes 12 boletos",
        ),
        ("Prizes. You have 1 ticket", "Premios. Tienes 1 boleto"),
        ("8 Giant bear: 300 tickets", "8 Oso gigante: 300 boletos"),
        ("0 Close", "0 Cerrar"),
    ] {
        assert_eq!(spanish(line), said);
    }
    for kind in ow_games::PierGameKind::ALL {
        let name = kind.name();
        assert_ne!(spanish(name), name);
    }
}

#[test]
fn what_nobody_planned_is_told() {
    for (text, said) in [
        (
            "Noor left the trail and did not come back. Look about 150 m to the north-east, and listen.",
            "Noor dejó el sendero y no ha vuelto. Busca a unos 150 m al noreste y escucha.",
        ),
        (
            "Noor! I was so worried. Take this for your trouble: $40.00.",
            "¡Noor! Qué preocupación. Toma esto por la molestia: $40.00.",
        ),
        (
            "An aeroplane is in trouble! It comes down in the water, 120 m to the west.",
            "¡Un avión está en apuros! Baja en el agua, a 120 m al oeste.",
        ),
        (
            "The road cracks and sags, 24 m to the south. Keep away!",
            "La calzada se agrieta y se hunde, a 24 m al sur. ¡No te acerques!",
        ),
        (
            "The pilot is in the water, 80 m to the south.",
            "Hay un piloto en el agua, a 80 m al sur.",
        ),
        (
            "Somebody calls for help, to the east.",
            "Alguien pide ayuda, al este.",
        ),
        (
            "Press E to ask the pilot if they are hurt",
            "Pulsa E para preguntar si hay heridas",
        ),
        ("The road has fallen in!", "¡La calzada se ha hundido!"),
        (
            "The wind has blown a tree down over the road, 40 m to the north.",
            "El viento ha tirado un árbol sobre la calzada, a 40 m al norte.",
        ),
        (
            "The traffic lights 60 m to the north-east flash red. Stop there and go in turn.",
            "Los semáforos a 60 m al noreste parpadean en rojo. Detente y pasa por turnos.",
        ),
        (
            "The police are after a car, 90 m to the west. Keep out of its way, or stop it.",
            "La policía persigue un coche, a 90 m al oeste. Apártate de su camino o páralo.",
        ),
        (
            "14:20  The driver has got away from the police.",
            "14:20  Quien huía ha escapado de la policía.",
        ),
    ] {
        assert_eq!(spanish(text), said);
    }
}

#[test]
fn what_somebody_types_stays_as_it_is_in_a_line_of_their_language() {
    let mut interpreter = Interpreter::default();
    interpreter.speak(Language::Arabic, &Phrasebooks::default());
    // "Sound" is in the book too, and is not put in Arabic for them.
    let typed = crate::play::Hud::talk_widgets(&[], Some("Sound"), Some("abc"), "", &|line| {
        interpreter.turn(line)
    });
    let texts: Vec<&str> = typed
        .iter()
        .filter_map(|placed| match &placed.widget {
            Widget::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(texts, ["قل: Sound_", "مفتاح Alt الأيسر: abc"]);
}

#[test]
fn jets_and_loads_on_a_line_are_told() {
    for (text, said) in [
        (
            "power 80%   flaps for landing   wheels up",
            "potencia 80%   flaps de aterrizaje   tren arriba",
        ),
        (
            "Your wheels are up. Press G to lower them before you land",
            "Llevas el tren arriba. Pulsa G para bajarlo antes de aterrizar",
        ),
        (
            "Press G to lift the car below on a line",
            "Pulsa G para izar con un cable el coche de abajo",
        ),
        ("Hooked up. Climb slowly.", "Enganchado. Sube despacio."),
        (
            "That is too heavy for this helicopter.",
            "Pesa demasiado para este helicóptero.",
        ),
        ("Get in the jet", "Sube al reactor"),
    ] {
        assert_eq!(spanish(text), said);
    }
}

#[test]
fn the_lists_of_the_globe_the_wheel_and_the_end_of_a_life_are_in_every_book() {
    use crate::earth::{almanac_lines, survey_lines};
    let mut lines = almanac_lines();
    lines.extend(survey_lines());
    lines.extend(
        [
            crate::play::WHEEL_HEADING,
            "You carry nothing to hold",
            "9 Empty hands",
            "D-pad up, held",
            "You are badly hurt. Wait for help, or press E to go on as somebody else",
            "You are badly hurt. Wait for help, or press E to let go of life",
            "Your life has ended. Press E to begin another from the start",
            "This was your life.",
            "Another life begins.",
            "You died. You go on as Maria Lopez.",
            "That life has ended for good",
            "Only 120 MB are left to save to. Make room soon, or the game cannot be saved",
            "There is no room left, so the game was not saved. Make room and save it again",
            "There is no ground there",
            "Time",
            "Pins",
            "D-pad up",
        ]
        .map(str::to_owned),
    );
    for language in [Language::Spanish, Language::Arabic] {
        for line in &lines {
            // A date reads the same everywhere.
            let words = line.trim_start_matches(|it: char| it.is_ascii_digit() || it == ' ');
            let said = language.line(line);
            assert!(said != *line, "{language:?}: {line}");
            for part in words.split(['.', ':']).map(str::trim) {
                let is_word = part.len() > 4 && part.chars().any(|it| it.is_lowercase());
                let is_name = part.contains("Maria");
                assert!(
                    !is_word || is_name || !said.contains(part),
                    "{language:?}: {line} is said {said}"
                );
            }
        }
    }
}

#[test]
fn what_is_on_in_town_is_in_every_book() {
    let mut lines = crate::play::whats_on_told();
    lines.extend(
        [
            "4 Messages, and what is on in town",
            "2 What is on in town",
            "People in the street tell you the way once it is on.",
        ]
        .map(str::to_owned),
    );
    for language in [Language::Spanish, Language::Arabic] {
        for line in &lines {
            assert_ne!(language.line(line), *line, "{language:?}");
        }
    }
    assert_eq!(
        spanish("Street market: Saturday at 08:00"),
        "Mercado callejero: el sábado a las 08:00"
    );
    assert_eq!(
        spanish("Lantern Festival: 20 February"),
        "Festival de los Farolillos: 20 febrero"
    );
}

#[test]
fn a_pilot_is_told_what_to_do_in_every_book() {
    for language in [Language::Spanish, Language::Arabic] {
        for line in [
            "Press F for flaps before you take off",
            "Press F for flaps before you take off, E to get out",
            "Press G to fold the wheels away",
            "Press F twice to take the flaps in",
            "Press F to take the flaps in",
            "Press F for more flaps, to land slower",
            "Let go of A and D to level the wings",
            "You sink too fast to land. Hold Space to lift the nose",
            "You fly too slowly. Hold W for more power",
            "Union Station in 300 m. Hold S to stop there. Limit 80 km/h",
            "Hold S to take the power off and set it down",
            "Press F to let the water bucket down",
            "Hold W and C to lift the front wheel",
            "Missing: right wing tip. It may not fly",
            "Missing: right wing tip. It may not fly. Press E to get out",
            "An axe clears the fallen tree, or wait for the crew",
            "The line has parted: fly more gently with a load",
            "To lift the car go 12 m to the left",
            "To lift the car go 7 m ahead",
            "To lift what lies there go 3 m back",
            "To lift what lies there come 2 m lower",
            "To lift the car come 5 m lower",
            "The rotor is getting up to speed: 40%. Hold Space to take off",
        ] {
            let said = language.line(line);
            assert_ne!(said, line);
            let has_english = [
                "lift", "ahead", "back", "wheels", "parted", "bucket", "wing", "may not",
                "rotor is",
            ]
            .iter()
            .any(|word| said.contains(word));
            assert!(!has_english, "{said}");
        }
    }
}

#[test]
fn what_grows_is_told() {
    for language in [Language::Spanish, Language::Arabic] {
        for line in [
            "Press E to pick a peach",
            "Press E to pick the tomatoes",
            "You have no room for some olives.",
            "Your tomatoes: half grown, the soil is moist. R waters it",
            "Your corn: just sown, the soil is dry",
            "Watering can. R waters what you grow",
            "Bean seeds. R digs a bed and sows it",
            "Young fig tree. R plants it",
            "Young fig tree: in your hand. On open earth, R plants it.",
            "Bean seeds: in your hand. On open earth, R digs a bed and sows it.",
            "You sow it. Keep the soil moist.",
            "You plant it. It grows over the years.",
            "Nothing grows here: it takes open earth.",
        ] {
            let said = language.line(line);
            let left = [
                "soil", "pick", "Your", "waters", "grow", "earth", "sown", "tree",
            ];
            assert!(!left.iter().any(|word| said.contains(word)), "{said}");
        }
    }
}

#[test]
fn machines_are_told_of() {
    for (text, said) in [
        (
            "Press E to drive the forklift",
            "Pulsa E para conducir la carretilla elevadora",
        ),
        ("Press E to work the crane", "Pulsa E para manejar la grúa"),
        (
            "Press 1 to winch the car onto the bed, E to get out",
            "Pulsa 1 para subir el auto a la plataforma, E para bajar",
        ),
        (
            "C sets it down, Space lifts it higher",
            "C lo baja, Espacio lo sube más",
        ),
        (
            "The bucket is in the air. C lowers the arm.",
            "La cuchara está en el aire. C baja el brazo.",
        ),
        (
            "Bring the hook down to something. Press E to step away",
            "Baja el gancho hasta algo. Pulsa E para apartarte",
        ),
    ] {
        assert_eq!(spanish(text), said);
    }
}

#[test]
fn what_is_said_of_boots_people_and_practice_is_in_every_book() {
    for line in [
        "How do you go on?",
        "There is no safe place near here.",
        "1 Wake in a hospital, well again, for a bill",
        "2 Come round near here, still sore, for nothing",
        "3 Go on as somebody else near here",
        "0 Wait for help",
        "You leave behind all that is yours: money, things, homes and friends.",
        "2 No, go back",
        "You come round near by.",
        "9 Put something into the boot of this car",
        "9 Take something out of the boot",
        "The boot holds 2.5 of 80 kg.",
        "In the boot now: Cup of coffee",
        "You take this out: Cup of coffee",
        "There is no room for it in the boot.",
        "1 People I know",
        "1 Ada Park, a friend",
        "Ada Park: I am about 40 m north of you.",
        "Ada Park: I am not near you now. See you around!",
        "Ada Park does not want to talk to you.",
        "That is as far as you can practise. You are back at the start.",
        "3 Practise driving, flying and tools, where nothing counts",
        "3 Leave the practice area, with all that is yours",
    ] {
        for language in [Language::Spanish, Language::Arabic] {
            assert_ne!(language.line(line), line, "{language:?}");
        }
    }
    assert_eq!(
        spanish(
            "An officer stopped you for pushing people. They look through your bag and your car and take back: Cup of coffee. Penalty: $300.00."
        ),
        "Un agente te ha detenido por empujar a la gente. Registran tu bolsa y tu auto y recuperan: Taza de café. Sanción: $300.00.",
    );
    assert_eq!(
        spanish("Ada Park: I am about 40 m north of you."),
        "Ada Park: Estoy a unos 40 m al norte de ti.",
    );
}
