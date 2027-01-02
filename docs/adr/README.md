# Architecture decision records

One short file per decision: context, options, decision, consequences. A record
is required for a new or changed port, a new dependency, a format change, a new
core crate, and any exception to the engineering standards.

| No. | Decision |
| --- | --- |
| [0001](0001-standard-library-only-core.md) | The core uses the standard library only |
| [0002](0002-own-entity-store.md) | The core owns its entity store |
| [0003](0003-server-and-client-halves.md) | Server and client halves from the first commit |
| [0004](0004-core-crate-order.md) | Fixed core crate order, and the added `ow-wire` crate |
| [0005](0005-port-shape.md) | The shape every port follows |
| [0006](0006-working-null-adapters.md) | Three null adapters do real work |
| [0007](0007-local-ci.md) | Checks run from a local script, with no hosted workflows |
| [0008](0008-earth-and-streaming-core-crates.md) | Core crates for the Earth, terrain, streaming and sky |
| [0009](0009-tileset-index-and-tile-store.md) | The tileset index, the tile store and the Earth viewer |
| [0010](0010-built-layer-and-regional-tilesets.md) | The built layer, regional tilesets and world states |
| [0011](0011-physics-and-play.md) | Physics and play |
| [0012](0012-air-water-and-traversal-gear.md) | Air, water and traversal gear |
| [0013](0013-people-shops-and-belongings.md) | People, shops and belongings |
| [0014](0014-weather-traffic-wildlife-scripts-and-replays.md) | Weather, traffic, wildlife, scripts and replays |
| [0015](0015-damage-debris-and-saved-games.md) | Damage, debris and saved games |
| [0016](0016-knock-downs-fear-and-fines.md) | Knock-downs, fear and fines |
| [0017](0017-pushes-and-the-law.md) | Pushes and the law |
| [0018](0018-the-submersible.md) | The submersible |
| [0019](0019-earthquakes.md) | Earthquakes |
| [0020](0020-the-pet-dog.md) | The pet dog |
| [0021](0021-fishing.md) | Fishing |
| [0022](0022-the-bicycle.md) | The bicycle |
| [0023](0023-crashes-with-traffic.md) | Crashes with cars in traffic |
| [0024](0024-people-stand-in-the-way.md) | People stand in a walker's way |
| [0025](0025-surfing.md) | Surfing |
| [0026](0026-storm-surge.md) | A storm surge |
| [0027](0027-what-each-client-is-sent.md) | What each client is sent |
| [0028](0028-joining-talking-and-being-put-out.md) | Joining, talking and being put out |
| [0029](0029-your-own-steps-at-once.md) | Your own steps are shown at once |
| [0030](0030-what-a-second-physics-adapter-found.md) | What a second physics adapter found |
| [0031](0031-a-crowd-takes-turns.md) | In a crowd, far things take turns |
| [0032](0032-several-servers-for-one-map.md) | Several servers for one map, and a player handed between them |
| [0033](0033-a-driven-car-crosses-with-its-driver.md) | A driven car is handed between servers with its driver |
| [0034](0034-neighbouring-servers-share-one-street.md) | Neighbouring servers share one street |
| [0035](0035-who-goes-first-where-roads-meet.md) | Who goes first where roads meet |
| [0036](0036-rain-and-clouds-are-drawn-through-the-same-port.md) | Rain and clouds are drawn through the same port |
| [0037](0037-a-session-saves-itself.md) | A session saves itself while it is played |
| [0038](0038-ripples-tilt-the-sea-without-moving-it.md) | Ripples tilt the sea without moving it |
| [0039](0039-machines-are-trees-of-parts.md) | Machines are trees of parts, and the big wheel is the first |
| [0040](0040-the-power-can-be-cut.md) | The power can be cut |
| [0041](0041-one-swell-is-drawn-and-floated-on.md) | One swell is drawn and floated on |
| [0042](0042-people-cross-where-the-cars-stop.md) | People cross where the cars stop |
| [0043](0043-street-lights-are-worked-out-from-the-roads.md) | Street lights are worked out from the roads |
| [0044](0044-parked-cars-are-worked-out-and-wake-when-wanted.md) | Parked cars are worked out from the roads and wake when wanted |
| [0045](0045-moderators-are-known-by-their-device.md) | Moderators are known by their device |
| [0046](0046-servers-say-what-they-are-to-whoever-asks.md) | Servers say what they are to whoever asks |
| [0047](0047-walls-stop-whoever-is-off-the-ground.md) | Walls stop whoever is off the ground |
| [0048](0048-games-are-rules-of-their-own-that-know-only-their-court.md) | Games are rules of their own that know only their court |
| [0049](0049-windows-are-one-picture-laid-over-every-wall.md) | Windows are one picture laid over every wall |
| [0050](0050-streets-are-painted-from-their-kind.md) | Streets are painted from their kind |
| [0051](0051-main-roads-have-lanes.md) | Main roads have lanes, and junctions are painted |
| [0052](0052-things-along-the-street.md) | Things along the street stand where the tile says a street would |
| [0053](0053-shops-have-fronts.md) | Shops have fronts |
| [0054](0054-bridges-one-way-roads-and-motorways.md) | Bridges, one-way roads and motorways |
| [0055](0055-things-the-map-knows-stand-where-it-has-them.md) | What the map knows to stand along a street stands where the map has it |
| [0056](0056-buses-run-between-the-real-stops.md) | Buses run between the real stops |
| [0057](0057-walls-fences-and-power-lines.md) | Walls, fences, hedges and power lines stand where the map has them |
| [0058](0058-people-go-on-along-the-next-road.md) | People go on along the next road |
| [0059](0059-fences-and-hedges-break.md) | Fences, hedges and power poles come down |
| [0060](0060-an-address-says-which-certificate-to-expect.md) | An address says which certificate to expect |
| [0061](0061-voices-carry-as-far-as-the-server-lets-them.md) | Voices carry as far as the server lets them |
| [0062](0062-voices-carry-over-the-edge-between-servers.md) | Voices carry over the edge between servers |
| [0063](0063-echo-is-taken-out-by-a-port.md) | Echo is taken out by a port that is given both sides |
| [0070](0070-bodies-can-be-joined.md) | Bodies can be joined |
| [0071](0071-what-living-bodies-are-made-of.md) | What living bodies are made of is a crate of its own |
| [0072](0072-people-fall-limb-by-limb.md) | People fall limb by limb |
| [0073](0073-animals-have-bodies.md) | Animals have bodies |
| [0074](0074-strikes-guards-and-injury.md) | Strikes, guards and injury |
| [0080](0080-landmarks-stand-in-place-of-the-map-s-blocks.md) | Landmarks stand in place of the blocks the map has |
| [0081](0081-riding-a-train-of-a-landmark.md) | Players ride the trains of landmarks |
| [0082](0082-decks-stand-on-piles.md) | A deck is open underneath and stands on piles |
| [0083](0083-carousels-and-halls-people-walk-into.md) | Landmarks have carousels, and halls people walk into |
| [0090](0090-buildings-differ.md) | Buildings differ in front, door and roof |
| [0091](0091-ground-has-a-grain-seen-from-near.md) | Ground has a grain that is seen from near |
| [0092](0092-cars-of-four-kinds-and-trees-with-leaves.md) | Cars of four kinds, and trees that have clumps and fronds |
| [0093](0093-detail-only-near-by-and-meshes-packed.md) | Doors and leaves only near by, and meshes counted as packed |
| [0094](0094-the-sun-casts-shadows.md) | The sun casts shadows where the device can draw them |
| [0095](0095-walls-and-guard-rails-break.md) | Garden walls and guard rails break when hit hard enough |
| [0096](0096-drivers-pass-on-the-other-side.md) | Drivers pass someone slow on the other side of the road |
| [0097](0097-trams-run-on-the-tracks.md) | Trams run on the tracks, and cars wait for them |
| [0098](0098-helicopters-hold-what-their-pilot-asks.md) | Helicopters hold what their pilot asks |
| [0099](0099-the-crew-trims-the-sail.md) | A sailing dinghy goes by the wind there is; the crew trims the sail and the player steers |
| [0100](0100-sounds-are-made-from-arithmetic.md) | Sounds are made from arithmetic in `ow-sound`, each with its real loudness, and measured |
| [0101](0101-the-audio-port-muffles-echoes-and-moves-sounds.md) | The audio port can muffle a sound, echo it, and change its pitch as it passes |
| [0102](0102-who-says-what-is-heard.md) | Clients work out what goes on; the server tells of what struck, broke or happened |
| [0103](0103-radio-stations-are-written-as-they-play.md) | Radio stations compose their music and speech as they play; nothing is recorded or sent |
| [0110](0110-timed-challenges.md) | Timed challenges |
| [0111](0111-a-replay-is-held-to-its-course.md) | A replay is held to its course |
| [0120](0120-tiles-are-made-beside-the-frame.md) | Tiles are made beside the frame and the tick |
| [0130](0130-what-can-be-held-worn-and-fired-is-in-the-catalogue.md) | What can be held, worn, thrown and fired is in the catalogue |
| [0131](0131-what-someone-holds-is-placed-by-whoever-draws-it.md) | What someone holds is placed by whoever draws it |
| [0132](0132-shots-are-points-that-the-core-flies.md) | Shots are points that the core flies |
| [0133](0133-taking-hold-and-nets-hold-nobody-for-long.md) | Taking hold of someone, and nets, hold nobody for long |
| [0134](0134-loose-things-are-carried-by-force.md) | Loose things are carried by force |
| [0135](0135-people-give-errands.md) | People give errands |
| [0136](0136-a-car-tows-another.md) | A car tows another |
| [0137](0137-paint-and-prices.md) | Cars can be painted and prices move |
| [0138](0138-people-remember-and-can-be-hired.md) | People remember, and can be hired |
| [0139](0139-people-sit-on-benches.md) | Players sit down on benches |
| [0140](0140-wild-plants-are-worked-out-from-the-land.md) | Wild plants are worked out from the land |
| [0141](0141-rain-feeds-the-land.md) | Rain feeds the plants and the plants feed the animals |
| [0142](0142-the-ground-is-coloured-by-the-season.md) | The ground is coloured by the season |
| [0143](0143-trunks-are-solid-and-scrub-slows.md) | Trunks are solid and scrub slows people |
| [0144](0144-the-wind-moves-leaves.md) | The wind moves leaves |
| [0150](0150-a-full-bag-slows-and-cars-burn-petrol.md) | A full bag slows people, and cars burn petrol |
| [0151](0151-cars-take-better-parts.md) | Cars take better parts |
| [0152](0152-players-own-houses.md) | Players own houses |
| [0153](0153-shots-frighten-animals.md) | Shots frighten animals and hurt none |
| [0154](0154-company-goes-where-you-go.md) | Company goes where you go |
| [0155](0155-motorcycles-and-boats-burn-petrol.md) | Motorcycles and boats burn petrol |
| [0156](0156-people-sit-and-every-car-is-kept.md) | People sit on benches, and every car of a player's is kept |
| [0157](0157-aircraft-burn-fuel-and-rides-are-kept.md) | Aircraft burn fuel, and what a player rides is kept |
| [0158](0158-shots-put-street-lamps-out.md) | Shots put street lamps out |
| [0159](0159-players-walk-into-their-houses.md) | Players walk into the houses they own |
| [0160](0160-a-jet-ski-steers-by-its-jet.md) | A jet ski turns by its jet, and hardly with the throttle let go |
| [0161](0161-people-have-bodies-and-walk.md) | People are drawn with rounded bodies and their own looks, and walk and run |
| [0162](0162-white-water.md) | Boats leave wakes of foam, and breakers are drawn as waves |
| [0163](0163-motorcycles-and-bicycles-in-traffic.md) | Motorcycles and bicycles go along with the traffic, and riders fall off when struck |
| [0164](0164-music-on-the-street.md) | Somebody plays outside some shops, and people stop to listen |
| [0165](0165-street-markets.md) | Markets are held in streets without cars |
| [0166](0166-townspeople-take-the-tram.md) | Townspeople take the tram |
| [0167](0167-a-band-plays-of-an-evening.md) | A band plays of an evening where markets are held |
| [0168](0168-scooters-are-hired-by-the-minute.md) | Scooters are hired by the minute |
| [0169](0169-rain-brings-steep-banks-down.md) | Rain brings steep banks down on the roads |
| [0170](0170-rooms-are-a-box-behind-their-door.md) | Rooms are a box behind their door |
| [0171](0171-shots-break-shop-windows.md) | Shots break shop windows |
| [0172](0172-boats-fill-up-at-piers.md) | Boats fill up at piers |
| [0173](0173-spikes-let-tyres-down.md) | Spikes let a car's tyres down |
| [0180](0180-road-works-close-a-lane.md) | Road works close a lane |
| [0181](0181-edges-in-reach-are-climbed.md) | Edges in reach are climbed |
| [0182](0182-gamepads-and-touch-screens-press-keys.md) | Gamepads and touch screens press keys |
| [0183](0183-a-few-buildings-are-unfinished.md) | A few buildings are unfinished |
| [0184](0184-pictures-are-taken-with-a-camera-of-their-own.md) | Pictures are taken with a camera of their own |
| [0185](0185-settings-belong-to-the-player-and-are-lists.md) | Settings belong to the player and are lists |
| [0186](0186-the-bay-has-seasons.md) | The bay has seasons |
| [0187](0187-ambulances-come-for-the-ill.md) | Ambulances come for the ill |
| [0188](0188-police-cars-come-after-those-who-drive.md) | Police cars come after those who drive |
| [0189](0189-a-sky-with-the-moon-and-the-real-stars.md) | A sky with the moon and the real stars |
| [0190](0190-the-sea-rises-and-falls-with-the-real-tide.md) | The sea rises and falls with the real tide |
| [0191](0191-grunion-run-on-their-nights.md) | Grunion run on their nights |
| [0192](0192-ladders-down-the-sides-of-piers.md) | Ladders down the sides of piers |
| [0193](0193-lifeguards-fetch-swimmers-in-trouble.md) | Lifeguards fetch swimmers in trouble |
| [0194](0194-a-phone-that-calls-cabs.md) | A phone that calls cabs |
| [0195](0195-whales-leap-and-sea-lions-haul-out.md) | Whales leap and sea lions haul out |
| [0196](0196-fire-engines-come-to-burning-trees.md) | Fire engines come to burning trees |
| [0197](0197-small-animals-are-drawn-and-snakes-are-played.md) | Small animals are drawn by each client, and rattlesnakes are played |
| [0198](0198-eclipses-happen-when-they-do.md) | Eclipses happen when they do |
| [0199](0199-gamepads-shake-through-the-platform-port.md) | Gamepads shake through the platform port |
| [0200](0200-broken-hydrants-send-water-up.md) | Broken hydrants send water up |
| [0201](0201-a-car-left-behind-is-brought-by-phone.md) | A car left behind is brought by phone |
| [0202](0202-headlights-follow-from-what-has-moved.md) | Headlights follow from what has moved |
| [0203](0203-lifts-ride-outside-the-wall.md) | Lifts ride outside the wall |
| [0204](0204-measures-are-turned-as-they-are-drawn.md) | Measures are turned into feet and miles as they are drawn |
| [0205](0205-water-mains-burst-under-the-road.md) | Water mains burst under the road, and lifts go on without the mains |
| [0206](0206-tsunamis-and-phones-without-a-signal.md) | Tsunami advisories, and phones without a signal |
| [0207](0207-film-crews-take-the-place-of-a-stage.md) | Film crews take the place of a stage |
| [0208](0208-lawn-sprinklers-follow-from-the-clock.md) | Lawn sprinklers follow from the clock |
| [0209](0209-who-turns-is-told-apart-from-how-cars-look.md) | Who signals a turn is told in the player's status |
| [0210](0210-umbrellas-are-the-clients-own.md) | Umbrellas are put up by the client |
| [0211](0211-a-ridden-skateboard-stays-in-the-bag.md) | A skateboard that is ridden stays in the bag |
| [0212](0212-the-client-decides-what-is-read-aloud.md) | The client decides what is read aloud |
| [0213](0213-gas-leaks-until-the-brigade-comes.md) | Gas leaks until the fire brigade shuts it off |
| [0214](0214-cars-look-as-hard-as-they-were-hit.md) | Cars look as hard as they were hit |
| [0215](0215-keys-for-one-hand.md) | Keys for one hand |
| [0216](0216-an-aeroplane-on-floats.md) | An aeroplane on floats |
| [0217](0217-digging-leaves-the-ground-whole.md) | Digging leaves the ground whole |
| [0218](0218-electric-cars-charge-at-street-lights.md) | Electric cars charge at street lights |
| [0219](0219-what-cannot-be-seen-to-move-is-not-sent.md) | What cannot be seen to move is not sent |
| [0220](0220-a-rising-sea-runs-in-over-the-shore.md) | A rising sea runs in over the shore |
| [0221](0221-letters-on-the-screen.md) | Letters on the screen |
| [0222](0222-the-ground-holds-a-car.md) | The ground under a car holds it, or holds it back |
| [0223](0223-marks-are-left-by-each-client.md) | Each client leaves its own player's marks |
| [0224](0224-other-languages-are-phrasebooks-on-the-client.md) | Other languages are phrasebooks on the client |
| [0225](0225-the-tall-stairs-of-stations-move.md) | The tall stairs of stations move |
| [0226](0226-pools-and-ponds-are-openings-in-the-ground.md) | Pools and ponds are openings in the ground, held by the terrain tile |
| [0227](0227-creeks-lie-along-the-ground.md) | Creeks lie along the ground, and run with the rain |
| [0228](0228-gathered-gas-goes-off.md) | Gas that has gathered goes off, and leaves a crater |
| [0229](0229-horses-wait-at-stables.md) | Horses wait at stables, and carry a rider as a bike does |
| [0230](0230-a-bucket-under-the-helicopter.md) | A bucket under the helicopter swings on the server and weighs nothing |
| [0231](0231-a-live-material-can-change-its-look.md) | A live material can change its colour and its roughness |
| [0232](0232-tunnels-are-in-the-terrain-tile.md) | A tunnel is part of the terrain tile |
| [0233](0233-the-body-takes-heat-and-cold.md) | The body takes heat and cold, and it costs only breath |
| [0234](0234-clouds-shade-the-land-through-the-sun.md) | Clouds shade the land through a picture the sun shines through |
| [0235](0235-breaking-waves-make-rip-currents.md) | Breaking waves make currents along and out from the beach |
| [0236](0236-a-camera-beside-the-way.md) | A camera beside the way films vehicles |
| [0237](0237-roofs-carry-whoever-stands-on-them.md) | Roofs carry whoever stands on them |
| [0238](0238-help-uses-the-players-own-controls.md) | Help with driving and climbing uses the player's own controls |
| [0239](0239-the-client-works-out-where-a-throw-lands.md) | The client works out where a throw lands |
| [0240](0240-a-surface-may-be-smooth-in-places.md) | A material may name a picture of how rough it is from place to place, so that windows shine and walls do not |
| [0241](0241-blocks-have-cornices-bands-and-balconies.md) | Blocks have cornices, bands and balconies, and balconies can be stood on |
| [0242](0242-leaves-have-gaps-between-them.md) | A surface may leave out what has little alpha, and crowns of trees have gaps between their leaves |
| [0243](0243-people-dress-differently.md) | People wear short or long clothes, caps, glasses and beards, by who they are |
| [0244](0244-shops-show-what-they-sell.md) | Shop windows show goods by the kind of shop, drawn from near only |
| [0245](0245-a-wingsuit-has-wings.md) | A wingsuit is a figure of its own with wings; play messages are version 56 |
| [0246](0246-houses-have-something-planted-before-them.md) | Hedges and shrubs grow along the fronts of houses, drawn from near only |
| [0247](0247-houses-have-drives-paths-porches-and-chimneys.md) | Houses have drives, paths, porches and chimneys, drawn from near only |
| [0248](0248-bicycles-are-hired-from-docks.md) | Bicycles are hired from docks by the half hour, and cost more to leave elsewhere |
| [0249](0249-cars-have-the-small-parts-that-are-seen.md) | Cars have blinkers, sills, wipers and lighter glass, within the same count of triangles |
| [0250](0250-grass-grows-where-the-picture-is-green.md) | Tufts of grass stand near the camera where the picture of the ground is green |
| [0251](0251-bees-come-to-what-is-in-flower.md) | Bees come to wild plants in flower, on the client alone |
| [0252](0252-rays-and-sea-stars-live-on-the-sea-floor.md) | Rays and sea stars live on the sea floor near the shore, on the client alone |
| [0253](0253-streets-have-gutters-drains-and-covers.md) | Streets have gutters, drains, iron covers and filled trenches, made with the street mesh |
| [0254](0254-people-go-to-the-beach-on-fine-days.md) | People with umbrellas, chairs and towels are on the beach on fine days, on the client alone |
| [0255](0255-trees-sway-and-near-leaves-are-left-out.md) | Town trees sway in the wind, and leaves right before the camera are left out |
| [0256](0256-pavements-are-laid-of-slabs.md) | Pavements have joints between their slabs, drawn by the grain of the street |
| [0257](0257-people-run-and-races-are-held.md) | Some people run, and on Sunday mornings races are held on wide paths, which players can join |
| [0258](0258-fireworks-on-two-nights-of-the-year.md) | Fireworks on 4 July and at new year, which follow from the time players share |
| [0259](0259-rainbows-while-the-sun-gets-through.md) | A rainbow opposite the sun while it rains and part of the sky is clear |
| [0260](0260-airliners-pass-over.md) | Airliners on ways the application gives, with lights by night and trails high up |
| [0261](0261-people-stop-to-look.md) | People stop some way off what has happened, and some film it with their phones |
| [0262](0262-boats-have-decks.md) | Boats have a deck to climb onto, stand on and be carried by |
| [0263](0263-streets-on-foot-are-told-by-the-width-of-their-strips.md) | A street for people on foot is laid in strips; the one in the middle is walked, and its width says which it is |
| [0264](0264-car-parks-and-runways-are-areas.md) | Car parks, aprons and runways are outlines in a built tile; everybody lays out the same bays from them |
| [0265](0265-aeroplanes-stand-on-aprons.md) | Aeroplanes stand in rows on aprons, put out as helicopters are on helipads |
| [0266](0266-piers-have-boards.md) | The render port has boards beside slabs; piers are decked with them and low fences are open railings |
| [0267](0267-goods-near-and-slow-frames.md) | Goods of shops are drawn only near by, each shop on its own; slow frames take in more tiles |
| [0268](0268-crowns-of-sprays-and-lit-shade.md) | Near crowns are clumps with sprays of leaves; sunny ground lights the shade; runways have numbers |
| [0269](0269-walls-from-near.md) | Pictures of walls have 128 pixels a bay, with blinds, curtains, bricks of real size and grain |
| [0270](0270-starts-are-outside-walls.md) | A start within the walls of a building is moved to the nearest place outside |
| [0271](0271-traffic-lights-on-arms.md) | Traffic lights hang from an arm over the lanes, and their lenses shine at night |
| [0272](0272-names-in-the-street.md) | The names of shops and streets are to be read in the street |
| [0273](0273-rounded-street-corners.md) | The kerb goes round the corner where streets meet |
| [0274](0274-buildings-open-at-the-sides.md) | Roofs on posts and garages for cars are open at the sides |
| [0275](0275-buildings-look-like-what-they-are-for.md) | Churches, workshops, greenhouses, schools and offices look like what they are |
| [0276](0276-roofs-of-any-outline-covered.md) | Any outline can have a pitched roof, covered with shingles or clay tiles |
| [0277](0277-storeys-over-the-ground.md) | On a slope, storeys are counted from the highest ground and no window is buried |
| [0278](0278-lanes-for-bicycles.md) | Wide streets that go both ways have painted lanes for bicycles |
| [0279](0279-things-stand-on-streets-as-drawn.md) | People and cars are drawn on the street and not a few centimetres in it |
| [0280](0280-cars-break-down.md) | Now and then a car breaks down at the kerb, and a player can get it going |
| [0281](0281-sports-grounds-as-areas.md) | Courts, fields, playgrounds and golf courses are areas of a tile; their lines, nets and swings are worked out from the outline |
| [0282](0282-tennis-and-basketball.md) | People play tennis and basketball on the courts of the map, and a player can join them |
| [0283](0283-docks-and-boats-float-on-the-tide.md) | The docks of a harbour and the boats moored at them rise and fall with the tide |
| [0284](0284-boats-under-way-follow-the-shared-time.md) | Boats sail along the coast by day on routes the application gives; nothing of them is sent |
| [0285](0285-running-tracks-and-headstones.md) | Running tracks and cemeteries are grounds of a tile; lanes and headstones are worked out from the outline |
| [0286](0286-flagpoles-fly-two-flags.md) | Flagpoles stand along the streets in front of schools, fire stations and the like, with the flags of the country and the state |
| [0287](0287-people-run-laps-on-the-tracks.md) | People run laps on the running tracks by the shared time, and a player who runs there is timed |
| [0288](0288-boats-can-be-taken-off-their-berths.md) | An open motorboat on its berth is part of the tile until a player takes it, and goes back when nobody is near |
| [0289](0289-the-brush-covers-the-hills.md) | Ground under brush is drawn without the shade in its picture, and shrubs are clumps that cover more of it |
| [0290](0290-people-drink-in-the-street.md) | Fountains give breath back, machines sell water, and parks have tables; built tiles are format 15 |
| [0291](0291-footpaths-lean-with-the-ground.md) | A footpath on a slope leans with it, kept in the built tile for each point |
| [0292](0292-people-further-off-are-plainer.md) | People are drawn at three finenesses by how far off they are, made from the finest through a grid |
| [0293](0293-people-stand-on-paddleboards.md) | A paddleboard goes in strokes and turns by them, and others are out on calm days; play messages are version 60 |
| [0294](0294-fences-have-a-picture.md) | Boards, plaster and leaves are one picture worked out in code, and the colour stays in the corners |
| [0295](0295-food-trucks.md) | A food truck is a shop at a parking place near other shops, at lunch and in the evening |
| [0296](0296-pigeons.md) | Pigeons keep to benches and bins, fly up when somebody comes, and are drawn by each client alone |
| [0297](0297-lighter-walls-far-off.md) | Walls far off keep the windows that are in the ground, which halves what such buildings take |
| [0298](0298-garbage-trucks.md) | Garbage trucks come once a week to each neighbourhood, stop as buses do, and lift bins that clients draw |
| [0299](0299-squirrels.md) | Squirrels keep to a tree, hide behind its trunk, and are drawn by each client alone |
| [0300](0300-ice-cream-trucks.md) | Ice cream trucks go round slowly and stop for whoever waits at the kerb |
| [0301](0301-clear-view.md) | The camera comes in front of tents, tall vehicles and stop signs |
| [0302](0302-airships-along-the-coast.md) | Airships drift along the coast on ways the application gives, by the shared time |
| [0303](0303-shooting-stars.md) | Shooting stars come with the real showers of the year, and are the same for everybody |
| [0304](0304-kites-on-the-beach.md) | Some groups on the beach fly a kite in the wind or have built a sand castle |
| [0305](0305-people-come-out-for-ice-cream.md) | People on the street and from the houses near buy from an ice cream truck |
| [0306](0306-wheels-and-flight-sticks-are-learned.md) | A steering wheel or flight stick of any make is shown to the game once in the settings |
| [0307](0307-yard-sales.md) | On weekend mornings some houses sell second-hand things from a table on the grass |
| [0308](0308-billboards-on-roofs.md) | Billboards with invented advertisements stand on low roofs by main roads |
| [0309](0309-house-numbers.md) | Houses have invented numbers that grow along their street, and some a letter box at the kerb |
| [0310](0310-mail-carriers.md) | Somebody brings the mail on foot, from door to door and to the letter boxes at the kerb |
| [0311](0311-boards-in-the-wind-and-ships.md) | Windsurfers and kitesurfers come out with the wind, and ships go far out by day and night |
| [0312](0312-coin-telescopes.md) | For a dollar a player looks through a telescope on the pier or the bluff |
| [0313](0313-street-sweepers.md) | Once a week a sweeper goes along the kerb of every street with houses |
| [0314](0314-window-cleaners.md) | On working days somebody cleans the windows of a quarter of the tall buildings |
| [0315](0315-people-hold-their-ice-cream.md) | People hold the ice cream they bought at a truck, and bend the arm that holds it |
| [0316](0316-mail-trucks.md) | The mail comes in a truck that stands at the kerb while its carrier walks the street |
| [0317](0317-players-hold-their-ice-cream.md) | A player holds the ice cream they eat |
| [0318](0318-out-on-the-side-with-room.md) | Drivers get out on the right where something stands on the left |
| [0319](0319-paragliders.md) | Paragliders soar along ways through the air that the map names |
| [0320](0320-trees-are-climbed.md) | Jumping at the trunk of a tree takes hold of it, and it is climbed as a ladder is |
| [0321](0321-players-go-windsurfing.md) | A windsurfing board goes by its sail as a dinghy does, and skims once there is wind |
| [0322](0322-sanderlings-run-after-the-waves.md) | Sanderlings run up and down the beach before the waves, drawn by each client alone |
| [0323](0323-beaches-are-sand-to-the-water.md) | What is part sea and part sand in the picture of a beach is drawn as sand |
| [0324](0324-room-beside-a-vehicle.md) | Drivers look beside them, and people are pushed out the way that is free |
| [0325](0325-golf.md) | Golf is played on the map's courses, from the tee to the flag |
| [0326](0326-birds-rest-on-posts-by-the-water.md) | Gulls rest on street lights near the sea, and cormorants, pelicans and herons on the piles of docks |
| [0327](0327-cabs-come-and-drive.md) | A called cab comes along the roads and drives the player there |
| [0328](0328-drivers-go-round-a-car-someone-has-got-into.md) | Drivers keep going round a car that somebody has just got into |
| [0329](0329-players-drive-people-for-money.md) | A player can pick people up and drive them where they want to go for money |
| [0330](0330-a-metal-detector-finds-what-people-lost.md) | A metal detector tells where things lie in the ground, which follow from a number, and a spade brings them up |
| [0331](0331-thieves-snatch-bags-and-can-be-caught.md) | Now and then somebody snatches a bag near a player, who can stop the thief and bring it back |
| [0332](0332-skunks-opossums-and-owls-by-night.md) | Skunks, opossums and owls are about by night, and a skunk sprays whoever comes too near |
| [0333](0333-chess-tables-outdoors.md) | People play chess at tables outdoors, and a player may sit down with them |
| [0334](0334-rings-to-swing-along.md) | Rows of rings hang on the beach, and anybody may swing along them by hand |
| [0335](0335-paving-up-to-the-walls-of-shops.md) | The ground before shops and offices is paved up to their walls |
| [0336](0336-tables-before-cafes.md) | Cafes put tables out, and streets for people on foot are furnished |
| [0337](0337-murals-on-side-walls.md) | Murals of our own are painted on the side walls of low shops |
| [0338](0338-building-by-hand.md) | Building by hand is panels of lumber on a grid of their own, held by the corners they share |
| [0339](0339-sandcastles.md) | A sandcastle is parts on the sand without bodies, and does not last |
| [0340](0340-mud-runs-out-from-under-a-bank.md) | Mud runs out from under a bank after much rain, and tyres slip on it |
| [0341](0341-police-on-patrol.md) | Police cars drive in traffic, and stop players they see speeding or going over a red light |
| [0342](0342-sleep-passes-the-night.md) | Sleep at home or in a hotel puts the clock forward to the morning once everybody sleeps |
| [0343](0343-parked-cars-have-alarms.md) | Some cars at the kerb sound their horn and flash when they are taken or run into |
| [0344](0344-the-police-close-the-road-ahead.md) | The police close the road ahead of whoever drives on for long |
| [0345](0345-the-land-bends-the-wind.md) | Slopes, crests and buildings bend the wind near them, as part of a player's weather |
| [0346](0346-rain-runs-along-the-kerbs.md) | Rain water runs down the gutters into the drains, drawn near the eye alone |
| [0347](0347-parking-meters-take-money.md) | Parking meters take money, and cars get tickets |
| [0348](0348-rain-is-seen-far-off.md) | Rain is seen far off, before it comes and after it has gone |
| [0349](0349-crews-stand-before-their-stations.md) | Fire engines and ambulances stand before their stations and drive out from there |
| [0350](0350-a-parking-officer-walks-to-the-car.md) | A parking officer walks to a car with the ticket when somebody is near enough to see |
| [0351](0351-a-replay-gets-its-places-from-where-sessions-do.md) | A replay gets the places of its world from the same function as sessions |
| [0352](0352-leaves-are-cut-back-at-walls.md) | Leaves that would grow through the walls of a building are left out |
| [0353](0353-dry-hills-have-straw-and-brush-lies-along-slopes.md) | Dry hills have straw close by, and brush lies along the slope it grows on |
| [0354](0354-streets-lean-with-the-ground.md) | Streets lean with the ground, and what stands along them asks how high they are |
| [0355](0355-the-globe-has-clouds-and-city-lights.md) | The globe has clouds and city lights |
| [0356](0356-tide-pools-are-rock-with-life-laid-on-them.md) | Tide pools are rock, with life laid on them |
| [0357](0357-a-flood-is-the-sea-itself.md) | A flood is the sea itself |
| [0358](0358-dust-devils-follow-from-place-and-clock.md) | Dust devils follow from the place and the clock |
| [0359](0359-harbour-seals-where-sea-lions-might-be.md) | Harbour seals where sea lions might be |
| [0360](0360-what-is-in-view-is-sent-again-by-turns.md) | What is in view is sent again by turns |
| [0361](0361-leaves-thin-out-before-whom-the-camera-follows.md) | Leaves thin out before whom the camera follows |
| [0362](0362-shops-are-shut-for-the-night.md) | Shops are shut for the night |
| [0400](0400-drop-towers.md) | Drop towers are rides whose seats go up and fall by the shared play time |
| [0401](0401-townspeople-on-rides.md) | Townspeople line up, ride and walk off, worked out alike by every client and never sent |
| [0402](0402-landmarks-break.md) | Landmarks break piece by piece, and what a broken piece held up comes down with it |
| [0403](0403-pier-piles-break.md) | The piles of piers break under boats, jet skis and blasts, while the deck stays up |
| [0410](0410-runs-are-kept-by-the-player.md) | The client keeps a player's best and last run of each challenge, as what there was to see |
| [0411](0411-ghosts-and-watching-a-run.md) | A ghost to race and a run to watch are drawn by the client alone |
| [0420](0420-houses-have-an-upstairs.md) | Open houses have a room on every storey, stairs, real windows and enough lamps |
| [0421](0421-windows-of-houses-and-offices-break.md) | Shots and blasts break the windows of houses and offices |
| [0422](0422-houses-on-steep-ground-open.md) | Houses on steep ground open, with more steps and less deep rooms |
| [0430](0430-lengths-doors-and-ways-are-worked-out-once.md) | Lengths, front doors, bus stops and the ways of boats are worked out once, and cheaply in a browser |
| [0431](0431-errands-for-copies-of-the-program.md) | Work that is bytes in and bytes out can be run by another copy of the program |
| [0440](0440-vehicles-come-apart.md) | Vehicles are made of parts that hang loose, come off, lie in the world and are missed until they are paid for |
| [0441](0441-parts-are-cut-from-the-mesh-of-the-whole.md) | Lost and loose parts are cut from the mesh of the whole vehicle |
| [0450](0450-challenges-laid-out-in-the-game.md) | A player lays a challenge out by going where it leads, and shares it once they have finished it |
| [0451](0451-a-players-own-challenge-on-the-server.md) | A player begins a challenge alone on the server, which takes only timed courses and keeps a board of shared ones |
| [0452](0452-files-to-and-from-players.md) | Files that players pass on go through a port of their own |
| [0460](0460-gamepad-buttons-and-sticks.md) | A player chooses what each gamepad button and stick does, and a touch screen can be left-handed |
| [0461](0461-a-world-of-ones-own-goes-slower.md) | A world of a player's own can go at half to all of the usual speed; what times a person uses real seconds |
| [0462](0462-easy-colours-and-calm-lights.md) | Colours that nobody confuses, and lights that do not flash |
| [0463](0463-languages-read-from-the-right.md) | In a language read from the right the screen is a mirror of the usual; Arabic is the first |
| [0470](0470-the-globe-is-held-by-the-pointer.md) | The pointer holds the ground it is put on |
| [0471](0471-flights-rise-and-come-down.md) | A flight to a place rises, crosses and comes down as one move |
| [0472](0472-an-atlas-of-the-world.md) | The names and borders of the whole world are one file |
| [0473](0473-three-kinds-of-map.md) | The ground is drawn as a satellite picture, a street map or a terrain map |
| [0474](0474-stepping-into-the-world.md) | Whoever looks at the world can step into it and out again |
| [0480](0480-mods-are-text-laid-over-the-world.md) | A mod is one text file of rules, items, models, places and a script that the server lays over the world |
| [0481](0481-what-a-mod-may-do.md) | A mod does what it says it may, within fixed limits, and players' machines get only models in words |
| [0490](0490-people-go-into-shops.md) | Some who pass a shop go in by its door and come out with what they bought |
| [0491](0491-people-leave-their-houses-and-come-home.md) | People come out of houses near a player and go home to them, by the hour |
| [0492](0492-people-stop-to-talk-and-walk-in-pairs.md) | People who know each other stop to talk, and some walk in pairs |
| [0493](0493-people-speak-of-their-day.md) | People say what they are out for and what they saw or were told |
| [0494](0494-word-gets-round-of-who-did-harm.md) | Who sees a player do harm is wary of them and tells others, and the timid hide in shops |
| [0500](0500-invitations.md) | Friends come in by an invitation of the player's own, and a session can be for the invited only |
| [0501](0501-groups-know-where-each-other-is.md) | A group knows where its members are, shares marks and its own talk, and nobody else is told |
| [0502](0502-a-cab-to-a-friend.md) | A cab takes a player to a friend, and those who come by invitation start beside theirs |
| [0510](0510-weather-differs-from-place-to-place.md) | Weather is worked out for each place, from an outline of the coast and fronts that cross it |
| [0511](0511-low-cloud-off-the-sea.md) | Low cloud off the sea is a deck with an edge and a top, which hills stand out of |
| [0512](0512-lightning-is-seen.md) | Lightning is dealt out by time and place, so that it is seen, heard and strikes the same for all |
| [0513](0513-high-thin-cloud.md) | High thin cloud takes the colours of the sun after it has set on the ground |
| [0520](0520-lost-tiles-are-asked-for-again.md) | Tiles that could not be had are asked for again |
| [0521](0521-a-way-out-for-the-stuck.md) | Whoever is stuck has themselves put on open ground |
| [0522](0522-a-save-that-does-not-read-is-kept.md) | A saved game that does not read is kept and told of |
| [0523](0523-coming-back-to-a-server.md) | The client goes back to a server it lost by itself |
| [0524](0524-a-save-at-hand.md) | A save is kept at hand for a program that is ended without a turn |
| [0530](0530-waves-run-up-the-sand.md) | Waves run up the sand by a published formula, on the client alone, and leave it wet |
| [0531](0531-what-the-tide-leaves.md) | The tide leaves kelp, wood and shells in a line |
| [0532](0532-foam-on-the-sea.md) | The sea has whitecaps in a wind, foam in the shallows, and is clear where it is shallow |
| [0533](0533-bluffs-of-layered-earth.md) | Steep ground is drawn as layers of rock and earth with gullies |
| [0540](0540-walls-have-relief.md) | Walls and roofs have relief when seen from near, from the picture that says how rough they are |
| [0541](0541-soft-shade-where-things-meet-the-ground.md) | Strips and patches of soft shade lie where walls and things meet the ground |
| [0542](0542-fewer-dots-when-the-device-is-behind.md) | The scene is drawn with fewer dots than the screen has, on fine screens and when the device is behind |
| [0550](0550-buildings-come-down.md) | Walls bear weight, so that small buildings fall into heaps and large ones lose a bay when too much of them is gone |
| [0551](0551-street-things-and-walls-by-hand.md) | Street things come apart into their pieces, a wrench unbolts them and a sledgehammer breaks walls |
| [0560](0560-keeping-low.md) | Keeping low |
| [0561](0561-hanging-from-edges.md) | Hanging from edges |
| [0562](0562-smoother-steps-turns-and-jumps.md) | Smoother steps, turns and jumps |
| [0570](0570-streets-are-dressed-for-holidays.md) | The server says in one byte which holiday it is, and the client dresses the houses for it |
| [0571](0571-people-on-a-round.md) | Trick-or-treaters and the parade go by the clock along a line with stops |
| [0572](0572-beach-clean-ups-and-weddings.md) | On weekends people clean the beach and marry there, by turns along the coast |
| [0573](0573-wallets-and-lost-dogs.md) | People drop wallets and dogs run off, and the player chooses what to do |
| [0580](0580-files-that-mods-bring.md) | Mods bring models, pictures and sounds in files; the server hands them out and never opens one |
| [0581](0581-files-are-asked-for-in-parts.md) | A client asks for those files in parts and keeps them by their digest |
| [0582](0582-ports-hold-strangers-files-to-limits.md) | The model and audio ports hold a stranger's file to limits, and checks give them spoiled ones |
| [0590](0590-a-kind-of-car-drives-as-it-is.md) | The paint a car was made in says its kind, and each kind has rules of its own |
| [0591](0591-tyres-let-go-and-the-car-helps.md) | Tyres hold less once they slide, the engine drives one axle or both, and the car helps its driver |
| [0592](0592-sports-cars-vans-and-box-trucks.md) | Sports cars, delivery vans and box trucks stand and drive in the streets |
| [0600](0600-missions-are-scenarios-with-a-plot.md) | A mission is a scenario with people, choices and several endings |
| [0601](0601-missions-are-offered-in-the-street.md) | Townspeople offer missions, each to one player at a time |
| [0602](0602-every-ending-is-played.md) | An automatic player goes to every ending of a mission |
| [0610](0610-what-a-world-is-like-is-one-rule-set.md) | What a world is like is one rule set |
| [0611](0611-laws-of-a-world-change-while-it-is-played.md) | The laws of a world change while it is played |
| [0612](0612-surfaces-in-the-physics-port.md) | The physics port can be told how well things grip and bounce |
| [0613](0613-loose-things-float-and-cars-sink.md) | Loose things float and drift, and cars fill and sink |
| [0620](0620-a-library-of-models.md) | Things have models made in code, in a crate that streets, items and mods share |
| [0621](0621-broken-pieces-look-broken.md) | A broken piece looks like the material it is of, and what is knocked off whole keeps its shape |
| [0622](0622-street-furniture-from-near-by.md) | Street furniture is drawn with all there is to it within 55 m |
| [0623](0623-homes-seen-with-models.md) | The furniture of a home is seen as models and walked into as boxes |
| [0630](0630-buildings-have-a-style.md) | A building has a style from its tile, and a table says what that looks like |
| [0631](0631-planted-strips-and-medians.md) | Streets with houses have a planted strip past the kerb, and wide streets grass between their halves |
| [0640](0640-a-menu-that-leads-to-everything.md) | Escape, Start and a Menu button open a menu that leads to everything, by pressing the keys for it |
| [0641](0641-lists-are-pointed-at.md) | Lists are chosen from with a mouse, or with the arrows and Enter |
| [0642](0642-hints-and-what-can-be-done.md) | One table says what can be done at each activity, for a list and for first-time hints |
| [0643](0643-the-mouse-looks-around-by-itself.md) | The mouse looks around from a click on, and a device says when it lets go of the pointer |
| [0650](0650-animals-move-their-bodies.md) | Animals move their legs, heads and wings, worked out where they are drawn |
| [0651](0651-fish-in-the-bay.md) | Fish and jellies follow from the clock, on the client alone |
| [0652](0652-more-kinds-of-animals.md) | Parakeets, vultures, quail, cats, hummingbirds and bats |
| [0653](0653-animals-that-hunt.md) | Pelicans plunge, coyotes run after rabbits, and what they are after gets away |
| [0660](0660-what-seldom-changes-is-worked-out-once.md) | What seldom changes is worked out once, or in turns |
| [0661](0661-paving-asks-only-the-streets-before-the-building.md) | Paving asks only the streets before the building |
| [0670](0670-a-save-holds-everyone.md) | A save holds everyone who was in a world, and a server's goes on when it is started again |
| [0671](0671-vehicles-stay-where-they-are-left.md) | A vehicle stays where it was left, written down while nobody is near |
| [0672](0672-the-town-mends-what-was-broken.md) | The town mends broken street things after some days, and records of damage follow their thing |
| [0673](0673-saved-games-to-choose-from.md) | Saved games are chosen from in the menu, and some are kept apart |
| [0680](0680-the-client-hears-what-it-sees.md) | Sounds of the newest features follow from what is shown, and the server says only four new kinds of noise |
| [0681](0681-voices-without-words.md) | People who talk have voices without words, each their own |
| [0690](0690-how-a-person-looks-is-one-number.md) | How a person looks is one number that follows from who they are |
| [0691](0691-bodies-faces-and-clothes-of-parts.md) | Bodies, faces, hair and clothes are put together from parts |
| [0692](0692-people-stand-look-and-walk-in-their-own-way.md) | People stand, look about, greet and walk in their own way |
| [0693](0693-players-choose-how-they-look.md) | Players choose how they look, and keep it with their settings |
| [0700](0700-orders-go-to-peoples-doors.md) | Orders go to people's doors |
| [0701](0701-players-serve-customers.md) | A player serves at a counter by choosing what was asked for |
| [0702](0702-offers-and-regulars.md) | A shop has an offer of the day and a price for regulars |
| [0703](0703-a-shop-can-be-owned.md) | A shop can be bought, and earns while it is open |
| [0710](0710-the-police-go-by-what-is-seen.md) | The police go by what somebody has seen, and look where they saw a player last |
| [0711](0711-worse-harm-brings-more-police.md) | Worse harm brings more police and a helicopter, and a penalty is for what was done |
| [0712](0712-the-badly-hurt-are-fetched.md) | The badly hurt, players too, are fetched by an ambulance and brought to a hospital |
| [0713](0713-lifeguards-at-their-posts.md) | Lifeguards stand at their posts by day, and the nearest goes |
| [0720](0720-town-trees-have-a-species-and-seasons.md) | A tree of the town has a species from its tile, and a table says how it looks through the year |
| [0721](0721-front-gardens-by-style.md) | What grows in front of a house goes by its style |
| [0730](0730-bus-lines.md) | Buses run on lines that the game that uses them names |
| [0731](0731-parking-at-the-kerb.md) | Drivers park at the kerb, and people drive off from it |
| [0732](0732-drivers-with-manners.md) | Drivers differ, turn right on red and keep junctions clear |
| [0733](0733-bicycles-ride-past-queues.md) | People on bicycles ride past a queue |
| [0740](0740-first-steps-are-done-by-doing.md) | First steps are the player's own, and done by doing them |
| [0741](0741-the-game-opens-with-ways-to-begin.md) | The game opens with the ways to begin, and the menu says what there is to do |
| [0750](0750-buildings-people-walk-into.md) | Offices, clinics, churches and other public buildings are places of a tile that people walk into |
| [0751](0751-what-halls-are-for.md) | People work and sit in halls near players, whose seats are benches for one and whose desks do something |
| [0770](0770-friends-ride-along.md) | Friends ride along in what one of them drives |
| [0771](0771-friends-do-a-mission-together.md) | Friends near whoever took a mission on do it with them, and each is paid |
| [0772](0772-friends-bring-orders-together.md) | Friends bring a shop's orders together and share what is paid |
| [0773](0773-the-police-and-a-friend-at-the-wheel.md) | The police follow a friend's car, and whoever drives on is sought too |
| [0774](0774-friends-hand-each-other-things.md) | Friends hand each other money and things |
| [0780](0780-lines-between-far-things.md) | A launcher ties two things up to 80 m apart, and a winch in the line takes it in |
| [0781](0781-trees-are-felled-by-hand.md) | An axe takes a share of a trunk with each blow, by how thick it is, and leaves lumber |
| [0782](0782-binoculars-are-a-telescope-in-the-hand.md) | Binoculars are looked through as a telescope is, for as long as one stands still |
| [0783](0783-the-dog-fetches-a-ball.md) | The dog runs after a tennis ball its owner throws, and brings it back into their bag |
| [0790](0790-what-takes-long-about-a-tile-is-done-beside-the-tick.md) | What takes long about a tile is worked out beside the tick, or in counted turns |
| [0791](0791-first-on-the-map-then-in-metres.md) | Searches pass over what cannot be near by degrees first, and measure in metres second |
| [0792](0792-first-uses-do-not-hold-up-a-frame.md) | Sounds and bodies are made beside the frame that first needs them |
| [0800](0800-hitches-are-forces.md) | What is towed is held by forces, and nothing is joined |
| [0801](0801-dirt-bikes-and-kayaks.md) | A dirt bike flies when the ground falls away, and a kayak is a board with a hollow |
| [0802](0802-yards.md) | Vehicles wait in yards that the game names |
| [0810](0810-light-patterns-on-the-sea-floor.md) | The sun throws a net of light on the shallow sea floor |
| [0811](0811-the-sea-takes-footprints-away.md) | The sea takes footprints away |
| [0812](0812-swimmers-with-bodies-that-bend.md) | Dolphins, whales, sharks and sea lions have bodies that bend |
| [0813](0813-crabs-and-an-octopus.md) | Crabs on the wet sand, crabs and octopus on the sea floor |
| [0820](0820-weather-warnings-come-on-the-phone.md) | Warnings of the weather come on the phone |
| [0821](0821-films-are-cut-from-moments-of-play.md) | Films are cut from moments of play that the client keeps |
| [0822](0822-the-core-is-given-copies-of-frames.md) | The core can ask for a copy of a frame, and for a focus |
| [0830](0830-sleepers-lie-down.md) | Whoever sleeps lies down with shut eyes, until the morning or the evening |
| [0831](0831-garages-driven-into.md) | The garage of a house a player owns is a room with a door that opens |
| [0832](0832-doors-taps-and-beds.md) | Doors, taps and beds in a house are worked where they are |
| [0833](0833-alarms-of-buildings.md) | Buildings have burglar alarms and halls have fire alarms |
| [0840](0840-a-saved-hitch-is-found-again.md) | What was hitched when a game was saved is hitched when it goes on |
| [0841](0841-a-car-stands-where-it-is-near-level.md) | A car left to itself stands where the ground is nearly level |
| [0842](0842-the-camera-goes-back-for-what-is-towed.md) | The camera goes back for what is towed |
| [0843](0843-the-nearer-seat-comes-first.md) | Between a friend's car and a free one, the nearer comes first |
| [0850](0850-crews-fetch-whoever-is-stuck.md) | A helicopter, a boat or a lifeguard fetches whoever is stuck on a cliff or out at sea, players too |
| [0851](0851-players-bring-others-to-safety.md) | Players can bring them to safety first, on foot, swimming, with a boat or with a helicopter and a line |
| [0852](0852-engines-set-out-from-stations.md) | Ambulances and fire engines set out from the station nearest to the call |
| [0860](0860-cover-behind-whatever-is-solid.md) | Whoever crouches before something solid keeps behind it, looks out from it and is hidden by it |
| [0861](0861-round-corners-and-from-edge-to-edge.md) | Whoever hangs goes round corners and leaps to an edge beside, behind or over them |
| [0870](0870-meshes-say-how-they-are-packed.md) | A mesh says how it is packed, and the budget counts what the graphics card holds |
| [0871](0871-ground-pictures-in-blocks.md) | A browser tab keeps ground pictures in blocks, in an eighth of the memory |
| [0872](0872-far-houses-leave-out-what-is-hidden.md) | Houses that are not close leave out boards, rafters and what the ground covers |
| [0880](0880-asking-people-things.md) | Anybody can be asked the same things, at desks and on seats too, and says what is so |
| [0881](0881-typed-words-change-only-what-is-said.md) | Words a player types to somebody change what is said and nothing else |
| [0882](0882-other-words-from-a-dialogue-adapter.md) | A dialogue adapter may reword small talk, never facts |
| [0890](0890-pets-of-several-kinds.md) | Pets of several kinds, and several at once |
| [0891](0891-saves-hold-all-pets.md) | Saves hold all pets |
| [0892](0892-animals-that-sit.md) | Animals that sit |
| [0910](0910-people-let-visitors-in.md) | People answer their doors and let visitors in |
| [0911](0911-breaking-into-homes.md) | A front door can be broken open, and those at home answer it |
| [0912](0912-a-flat-on-the-ground-floor.md) | Blocks of flats have one flat to walk into |
| [0920](0920-what-is-new-is-heard-too.md) | What came after the sixteen sounds is heard too: winches, hitches, paddles, calls for help, pets |
| [0921](0921-films-have-sound.md) | Films have sound, heard from their camera and wound onto a tape frame by frame |
| [0930](0930-large-buildings-come-down-a-wing-at-a-time.md) | Large buildings stand on wings, which come down one by one when too much of their walls is gone, and at last all of it |
| [0931](0931-damage-to-buildings-is-drawn-in-the-background.md) | A tile with damaged buildings is made again in the background, and what falls sinks into its heap |
| [0940](0940-a-status-tells-the-rain-along-the-way-the-weather-comes.md) | A player's status tells the rain up to 35 km off along the way weather comes, so that fronts are seen coming |
| [0941](0941-wind-lifts-dust-from-dry-ground.md) | Strong dry wind lifts dust, which shortens the view, and sand streams along the beach |
| [0942](0942-the-render-port-draws-hot-air.md) | The render port draws hot air near the horizon, with the sky shown in distant ground |
| [0950](0950-places-are-mods-of-ready-made-things.md) | A place is a mod of ready-made things and people |
| [0951](0951-places-are-put-up-while-the-world-runs.md) | Places are put up, changed and taken down while the world runs |
| [0952](0952-places-are-built-at-a-camera-in-the-world.md) | Places are built in the world itself, at a camera |
| [0960](0960-a-door-opens-without-holding-up-the-frame.md) | A front door opens without holding up the frame |
| [0961](0961-an-alarm-is-heard-in-its-own-building.md) | An alarm is heard in its own building |
| [0970](0970-three-hundred-models.md) | 224 more models made in code, and room on the wire for more |
| [0971](0971-shops-sell-things-one-can-tell-apart.md) | Goods in shops are models close by and boxes farther off |
| [0972](0972-more-in-homes-halls-and-streets.md) | More kinds of furniture, things in halls and things along streets |
| [0980](0980-drivers-fill-up-and-charge.md) | Drivers fill up at gas stations and charge at the kerb |
| [0981](0981-empty-tanks-flat-tyres-and-tows.md) | Empty tanks, flat tyres and tows |
| [0990](0990-the-view-comes-round-behind-a-vehicle.md) | The view comes round behind a vehicle, and over the shoulder in a small room |
| [0991](0991-ordinary-mishaps-do-not-end-an-outing.md) | Ordinary mishaps do not end an outing: walls, bills, beach take-offs, warnings |
| [0992](0992-no-garage-over-a-front-door.md) | No garage over a front door |
| [1000](1000-touch-buttons-keep-clear-of-the-words.md) | Buttons under the thumbs and words on the screen make room for each other |
| [1010](1010-caves-and-leaning-rocks-are-part-of-the-terrain-tile.md) | Caves, arches and leaning rocks are part of the terrain tile, as tunnels are |
| [1020](1020-others-are-drawn-on-a-steady-clock.md) | Others are drawn on a steady clock, as late as messages usually are |
| [1021](1021-the-server-sends-what-the-line-carries.md) | The server sends each player what their line carries |
| [1022](1022-speech-waits-as-long-as-it-must.md) | Speech is held as long as its frames are late, and said twice to those who lose some |
| [1023](1023-controls-are-let-go-when-a-line-drops.md) | Controls are let go when a player's line drops |
| [1024](1024-whom-a-player-does-not-hear-goes-with-them.md) | Whom a player does not hear goes with them to the next server |
| [1030](1030-work-is-told-where-a-mission-is.md) | Work is told where a mission is, and shown on the small map |
| [1031](1031-people-of-a-mission-turn-to-the-player.md) | The people of a mission look at the player, walk briskly and are kept apart from failures |
| [1032](1032-rides-say-when-they-leave.md) | Rides say when they leave, and are seen from where they look best |
| [1040](1040-a-piece-can-be-a-model-of-the-library.md) | A piece of a model can be a model of the library |
| [1041](1041-themes-groups-and-models-in-the-editor.md) | The editor's lists go from themes to groups to models |
| [1042](1042-library-models-weigh-by-their-triangles.md) | What a place may hold is counted by weight, and a model of the library weighs by its triangles |
| [1050](1050-the-camera-keeps-out-of-balconies-and-new-houses.md) | The camera keeps out of balconies and of what was just built |
| [1060](1060-flats-on-every-storey.md) | Flats on every storey, off halls with stairs |
| [1061](1061-a-lift-inside.md) | A lift between the halls of a building of flats |
| [1070](1070-a-mesh-is-made-ready-beside-the-frame.md) | A mesh is made ready for the renderer beside the frame |
| [1071](1071-what-is-worked-out-about-streets-goes-in-steps.md) | What is worked out about streets, doors and shops goes in small steps |
| [1080](1080-caves-storms-and-work-on-cars-are-heard.md) | Caves, storms, great falls and work on cars are heard |
| [1090](1090-trains-take-the-track-ahead-of-them.md) | Trains plan a way and take the track ahead of them |
| [1091](1091-level-crossings-close-by-the-trains.md) | Level crossings close by where the trains are |
| [1092](1092-players-drive-trains-and-trams.md) | Whoever sits in the cab drives, and the rails still guide |
| [1100](1100-a-place-changes-the-map-with-lines-of-its-own.md) | A place takes away, moves and adds what the map has with lines of its own; the tiles never change |
| [1101](1101-changed-tiles-are-read-again-while-they-stay.md) | Tiles that are changed are read again in the background while the old ones stay |
| [1102](1102-the-editor-takes-what-the-map-has.md) | The place editor takes what the map has in hand like its own things |
| [1110](1110-townspeople-ride-the-big-wheel.md) | Townspeople ride the big wheel, and the server says who sits where |
| [1111](1111-frogs-and-bat-rays-are-the-clients.md) | Frogs and bat rays are drawn by the client from its clock |
| [1112](1112-where-speed-limits-stand.md) | Speed limit signs stand along main roads, by the speeds that traffic keeps |
| [1113](1113-roller-skates-are-a-ride-from-the-bag.md) | Roller skates are put on from the bag and ride as the skateboard does |
| [1114](1114-lifts-that-get-stuck.md) | A lift may get stuck between floors, and whoever rings is helped sooner |
| [1115](1115-what-falls-strikes-its-neighbours.md) | A large building that falls breaks the walls beside it |
| [1116](1116-crews-with-ropes.md) | Half of those stuck on a cliff are fetched by a crew with ropes |
| [1117](1117-typed-arabic.md) | Whoever plays in Arabic types its letters, by where the keys are |
| [1120](1120-officers-feel-their-way-inside.md) | Officers feel their way inside buildings |
| [1121](1121-hiding-from-officers-inside.md) | A player can hide from officers inside, and get out |
| [1130](1130-games-of-skill-know-only-themselves.md) | The games of a pier know only themselves, and are games of skill |
| [1131](1131-stands-are-part-of-a-landmark-and-only-what-moves-is-sent.md) | Stands are part of a landmark, and only what moves in them is sent |
| [1140](1140-what-nobody-planned.md) | A lost walker, a march, bees, an aeroplane in trouble and an air show |
| [1141](1141-the-ground-opens-while-the-world-runs.md) | The ground opens while the world runs |
| [1142](1142-nobody-is-forgotten-while-the-line-is-down.md) | A client forgets nobody because its line was down |
| [1150](1150-people-are-out-in-groups.md) | People are out in families, with friends, and on guided tours |
| [1151](1151-the-school-run-is-traffic.md) | The school run is traffic, with grown-ups at the gate |
| [1152](1152-lives-go-on-over-the-years.md) | People move house, change jobs and grow older over the years |
| [1160](1160-each-device-is-held-its-own-way.md) | Each device is held its own way, and so can each gamepad be |
| [1161](1161-a-phone-steers-by-being-tilted.md) | A phone steers by being tilted |
| [1170](1170-riders-face-the-way-they-go.md) | Riders face the way they go |
| [1180](1180-roundabouts-are-gone-round-against-the-clock.md) | Traffic goes round roundabouts against the clock, and streets that lead to them give way |
| [1181](1181-streets-fall-to-their-gutters-and-have-holes.md) | Streets fall to their gutters and have holes that wheels feel |
| [1190](1190-fire-stations-with-bays.md) | Fire stations are halls with two bays |
| [1191](1191-back-into-the-bay.md) | Engines drive out of their bay and back into it in reverse |
| [1200](1200-trains-lifts-and-rooms-are-heard.md) | Trains, lifts, room doors and floors have sounds, and a storey between takes from them |
| [1201](1201-games-schools-and-movers-are-heard.md) | Arcade machines play tunes, balls roll, school bells ring and movers put boxes down |
| [1210](1210-a-third-library-of-models.md) | A third library of models, and a ninth theme in the editor |
| [1211](1211-more-kinds-of-goods-homes-and-halls.md) | Shops of one kind differ, and homes and halls hold more |
| [1212](1212-five-more-things-of-the-street.md) | Solar bins, ticket machines, phone booths, repair posts and dog stations |
| [1220](1220-sleepers-lie-in-their-beds.md) | Whoever sleeps at home is seen lying in bed |
| [1221](1221-friends-go-up-on-the-line.md) | A friend can go up on the line of a helicopter |
| [1222](1222-car-alarms-are-stopped.md) | A car alarm stops when somebody stops it |
| [1224](1224-hot-air-over-fires.md) | The air trembles over fires |
| [1225](1225-solar-panels-on-roofs.md) | Some houses have solar panels |
| [1230](1230-nobody-reaches-through-a-deck.md) | Nobody reaches through a deck to what stands under it |
| [1231](1231-a-screen-has-what-a-prompt-asks-for.md) | A screen has a button for every letter a prompt asks for |
| [1240](1240-a-playground-is-a-frame-and-what-moves-in-it.md) | A playground is a frame and what moves in it |
| [1241](1241-a-tree-is-climbed-to-its-first-branch.md) | A tree is climbed to its first branch, and one sits there |
| [1242](1242-flowers-are-picked-from-what-is-drawn.md) | Flowers are picked from what is drawn |
| [1250](1250-awnings-are-kept-by-the-dozen.md) | Awnings and balconies are kept by the dozen, with a ball round each dozen |
| [1251](1251-the-room-in-a-street-is-looked-for-once.md) | The room in a tile's streets is looked for once |
| [1252](1252-far-off-things-are-ruled-out-before-they-are-measured.md) | Tunnels, pools and roads far off are ruled out before they are measured |
| [1260](1260-places-to-go-have-a-height.md) | Places to go have a height, and ways know what is over them |
| [1261](1261-things-to-do-lists-everything.md) | "Things to do" lists everything there is |
| [1262](1262-people-leave-a-beach-the-sea-floods.md) | People leave a beach the sea floods |
| [1263](1263-platforms-tell-when-a-tram-comes.md) | Platforms tell when a tram comes |
| [1270](1270-shops-close-down-and-others-open.md) | Shops close down, stand empty and others open, following from the day |
| [1271](1271-what-runs-short-costs-more.md) | What runs short costs more in all shops, and people say why |
| [1272](1272-four-festivals-a-year.md) | Four festivals a year, with garlands and gates over the streets without cars |
| [1280](1280-rip-currents-go-by-the-tide.md) | Rip currents are strong at low water and weak at high water, and take townspeople too |
| [1281](1281-the-tide-runs-along-the-coast.md) | The tide runs up the coast while it rises and down while it falls |
| [1282](1282-rip-currents-are-seen.md) | Sandy water, foam, signs and flags show a rip current |
| [1290](1290-a-fourth-library-of-models-and-a-second-page-of-themes.md) | A fourth library of models, and a second page of themes |
| [1291](1291-yards-have-things-of-their-own.md) | Yards have things of their own |
| [1292](1292-building-sites-rooms-and-the-tide-line-hold-more.md) | Building sites, rooms and the tide line hold more |
| [1300](1300-nobody-reaches-through-a-wall.md) | Nobody reaches through a wall to what stands outside |
| [1301](1301-what-is-at-hand-comes-before-an-aircraft.md) | What is at hand comes before an aircraft some metres away |
| [1310](1310-festivals-playgrounds-and-rips-are-heard.md) | Stations, playgrounds, festivals, coast sirens and rip currents have sounds |
| [1320](1320-collision-shapes-are-worked-out-by-an-errand.md) | Collision shapes are worked out by an errand |
| [1321](1321-meshes-come-ready-for-the-renderer-from-an-errand.md) | Meshes come ready for the renderer from an errand |
| [1322](1322-the-ground-under-the-eye-is-asked-for-at-once.md) | The ground under the eye is asked for all at once |
| [1323](1323-what-a-page-makes-first-is-spread-over-frames.md) | What a page makes first is spread over frames |
| [1330](1330-storm-drains-are-worked-out-from-the-covers.md) | Storm drains are worked out from the covers in the streets |
| [1331](1331-a-tent-stays-in-the-bag-that-it-came-from.md) | A tent stays in the bag it came from, and dreams are of the day |
| [1332](1332-a-driver-who-goes-the-wrong-way-is-not-traffic.md) | A driver who goes the wrong way is a surprise and not traffic |
| [1333](1333-an-officer-holds-whom-they-have-stopped.md) | An officer holds whom they have stopped |
| [1334](1334-a-phone-has-no-signal-under-the-ground.md) | A phone has no signal under the ground or in a storm |
| [1335](1335-dust-devils-are-the-same-for-the-server.md) | Dust devils are worked out by the server as well |
| [1336](1336-solar-tables-lie-on-wide-flat-roofs.md) | Solar tables lie on wide flat roofs |
| [1340](1340-a-lift-lets-people-out-before-it-goes-on.md) | A lift lets people out before it goes on |
| [1341](1341-whoever-leaves-on-the-way-comes-back-beside-it.md) | Whoever leaves on the way comes back beside it |
| [1342](1342-what-only-one-can-have.md) | What only one can have is asked of everybody at once |
| [1343](1343-what-goes-on-is-for-every-player.md) | What goes on round about is for every player, not the first |
| [1350](1350-a-mesh-can-hang-on-bones.md) | A mesh can hang on bones, and the runtime says where they are |
| [1351](1351-players-look-like-characters-of-mods.md) | Players can look like characters that mods bring |
| [1352](1352-pictures-may-stay-in-blocks.md) | Pictures in KTX2 files may stay in the blocks a graphics card reads |
| [1353](1353-files-of-other-programs-come-through-the-import-port.md) | Files of other programs come in through the import port, and only into the tools |
| [1354](1354-the-mod-maker-works-out-what-is-solid.md) | What is brought in becomes a mod, and its solids are worked out |
| [1360](1360-a-fifth-library-of-models.md) | A fifth library of models, for harbors, beaches and streets |
| [1361](1361-what-stands-on-docks-follows-from-the-dock.md) | What stands on docks follows from the dock |
| [1362](1362-more-stands-along-streets-and-by-works.md) | More stands along streets and by building sites |
| [1370](1370-old-houses-come-down-and-new-ones-go-up.md) | Old houses come down and new ones go up over the years, following from the day |
| [1371](1371-each-festival-has-its-own-food-and-games.md) | Each festival has its own food, throwing booths and something to guess |
| [1372](1372-festivals-end-with-fireworks.md) | Festivals end with fireworks in their own colours |
| [1380](1380-a-world-says-what-its-place-is-like.md) | A world says what its place is like, and a check keeps real places out of the framework |
| [1381](1381-the-runtime-holds-only-ports-it-calls.md) | The runtime holds only the ports it calls |
| [1390](1390-names-give-way-to-what-a-player-is-told.md) | The names of streets and shops give way to what a player is told |
| [1400](1400-the-camera-keeps-to-the-middle-of-a-storm-drain.md) | The camera keeps to the middle of a storm drain |
| [1401](1401-waves-and-rips-are-for-open-shores.md) | Waves and rip currents are for open shores |
| [1402](1402-nobody-swims-up-through-what-floats-over-them.md) | Nobody swims up through what floats over them |
| [1410](1410-stunts-come-from-how-a-thing-rides.md) | Stunts come from how a thing rides, and are measured beside it |
| [1411](1411-trouble-in-the-streets-uses-what-is-there.md) | Trouble in the streets uses the drivers, crews and figures that are there |
| [1420](1420-drains-tents-docks-and-sites-are-heard.md) | Storm drains, tents, fireworks, docks, squares and building sites have sounds |
| [1430](1430-what-is-out-of-reach-is-passed-over-first.md) | What is surely out of reach is passed over before it is measured |
| [1431](1431-what-dies-away-in-a-note-is-multiplied-on.md) | What dies away in a note is multiplied on |
| [1440](1440-wheels-fold-and-flaps-come-down.md) | A jet, a heavy helicopter, wheels that fold and flaps |
| [1441](1441-loads-on-a-line-stay-bodies.md) | What a helicopter lifts stays a body in the physics |
| [1450](1450-missions-are-made-sheet-by-sheet.md) | A mission is made in the game, sheet by sheet |
| [1451](1451-what-goes-on-beside-the-scenes.md) | What goes on beside the scenes stands in lines of its own |
| [1452](1452-a-players-mission-on-a-server.md) | What a player's mission may do to a server's world |
| [1453](1453-what-somebody-did-becomes-a-mission.md) | What somebody did in free play becomes a mission |
| [1460](1460-what-is-far-from-everybody-takes-turns.md) | Players spread over the map cost what is near them, and the far takes turns |
| [1461](1461-clients-and-servers-compare-what-they-hold.md) | Clients and servers compare what they hold |
| [1462](1462-players-tell-of-other-players.md) | Players tell of other players |
| [1463](1463-watching-instead-of-playing.md) | Players watch instead of playing |
| [1464](1464-places-where-nobody-can-be-harmed.md) | Places where nobody can be harmed |
| [1470](1470-adapters-own-the-clock-of-what-is-measured.md) | What the parts of a frame take is gathered in the core and timed by the adapter |
| [1471](1471-versions-are-held-against-each-other-by-turns.md) | Two versions are held against each other on one machine, by turns |
| [1472](1472-a-long-run-is-judged-by-its-lows.md) | A run of hours is judged by its lowest values |
| [1473](1473-a-report-of-a-stop-stays-with-the-player.md) | The report of a stop stays on the player's computer |
| [1474](1474-detail-drops-on-battery.md) | Detail drops while a battery is run down |
| [1480](1480-a-mod-changes-another-in-its-text.md) | A mod changes another in its text, before anybody is told of either |
| [1481](1481-events-and-panels-of-mods.md) | Events and panels are lines of a mod, and what comes of them is its script's |
| [1482](1482-a-bundle-is-a-zip-that-packs-nothing.md) | A bundle is a ZIP archive that packs nothing |
| [1483](1483-tables-say-what-there-is.md) | Tables in the code say what there is, and pages are made from them |
| [1490](1490-headphones-hear-through-a-computed-head.md) | Who wears headphones hears through a head that is worked out, not measured |
| [1491](1491-a-step-is-of-the-ground-and-of-the-shoe.md) | A step is made of the ground and of the shoe |
| [1492](1492-a-score-is-written-as-it-is-played.md) | The score is written as it is played, and follows what happens |
| [1500](1500-a-sixth-library-of-models.md) | A sixth library of models, for gardens, farms, roads and feasts |
| [1501](1501-tiles-write-kinds-of-things-in-wide-numbers.md) | Tiles write kinds of things in wide numbers |
| [1502](1502-things-on-docks-come-down-and-move.md) | Things on docks come down and can be moved |
| [1510](1510-what-can-be-used-is-told-with-the-status.md) | What can be used is told with the player's status |
| [1511](1511-what-is-held-is-chosen-from-a-wheel.md) | What is held is chosen from a wheel |
| [1512](1512-a-steady-view-is-a-setting-of-four-steps.md) | A steady view is a setting of four steps |
| [1513](1513-one-hand-plays-with-any-device.md) | One hand plays with any device |
| [1514](1514-the-globe-has-its-season-and-weather-in-a-list.md) | The globe has its season and weather in a list |
| [1515](1515-heights-are-measured-between-pins.md) | Heights are measured between pins |
| [1516](1516-what-death-is-follows-from-a-rule.md) | What death is follows from a rule |
| [1517](1517-the-storage-port-says-how-much-room-is-left.md) | The storage port says how much room is left |
| [1520](1520-car-parks-get-their-roofs-and-arms-from-their-own-shape.md) | Car parks get their solar roofs and barrier arms from their own shape |
| [1521](1521-grass-is-trampled-where-it-is-drawn.md) | Grass is trampled where it is drawn |
| [1522](1522-a-race-takes-a-morning-and-guests-come-by-car.md) | A race takes a whole morning, and a hall's guests come with the traffic |
| [1523](1523-some-animals-hold-their-ground.md) | Some animals hold their ground against their own kind |
| [1524](1524-trim-and-holidays-are-worked-out-on-both-sides.md) | A boat's trim and the school holidays are worked out on both sides |
| [1530](1530-no-aircraft-stands-in-a-market.md) | No aircraft is parked where a market is held |
| [1550](1550-what-goes-on-goes-by-the-weather-there.md) | What goes on at a place goes by the weather there, not by the first player's |
| [1551](1551-what-was-taken-today-is-kept.md) | Flowers, oranges, drawers and purses taken today stay taken after a restart |
| [1552](1552-two-at-one-thing.md) | Two players at one tent, purse, question, load or chase |
| [1560](1560-light-from-all-around-has-a-direction.md) | Light from all around has a direction, and corners are darker |
| [1561](1561-fingers-close-round-what-is-held.md) | Fingers bend, and close round what is held |
| [1562](1562-light-aircraft-are-round-and-shops-in-brick-have-painted-fronts.md) | Light aircraft are round, and shops in brick have painted fronts |
| [1570](1570-a-seventh-library-of-models.md) | A seventh library of models, for the unkept and the working parts of a town |
| [1571](1571-rubbish-stands-behind-the-building-it-is-from.md) | Rubbish stands behind the building it is from |
| [1580](1580-a-new-player-is-told-where-they-stand.md) | What is new is told where it is used, until it was done once |
| [1581](1581-a-rider-can-push-a-bike-back.md) | A rider can push a bike back |
| [1582](1582-builders-are-known-by-what-they-wear.md) | Builders are known by the colours they wear |
| [1590](1590-what-happens-is-told-and-what-goes-on-is-seen.md) | What happens at once is told by the server, and what goes on is worked out from what is shown |
| [1600](1600-the-letter-board-types-whole-sentences.md) | The letter board types whole sentences |
| [1601](1601-what-is-told-keeps-off-lists-map-and-bars.md) | What is told keeps off lists, the map and the bars |
| [1610](1610-what-a-third-physics-engine-found.md) | What a third physics engine found: the port says how surfaces meet, what sides a mesh has and what a sweep finds from inside |
| [1620](1620-bars-are-shops-that-open-late.md) | Bars are shops that open when the others shut |
| [1621](1621-goods-come-by-truck-in-the-morning.md) | Goods come to shops by truck in the morning |
| [1622](1622-two-people-may-fall-out.md) | Two people may fall out, and a player can step in |
| [1623](1623-what-a-player-has-done-is-kept-with-their-settings.md) | What a player has done is kept with their settings |
| [1630](1630-the-longest-frames-are-kept-with-what-took-them.md) | The longest frames are kept with what took them |
| [1631](1631-a-step-of-a-job-takes-a-page-a-few-milliseconds.md) | A step of a job takes a page a few milliseconds |
| [1640](1640-machines-are-worked-on-the-server-and-their-loads-stay-bodies.md) | Machines are worked on the server, and their loads stay bodies |
| [1641](1641-a-digger-digs-the-holes-of-a-spade.md) | A digger digs the holes of a spade, and does not reshape the ground |
| [1642](1642-the-arm-of-a-tower-crane-is-no-building.md) | The arm of a tower crane is no building |
| [1643](1643-townspeople-work-machines-with-real-loads.md) | Townspeople work machines, with real loads |
| [1644](1644-a-car-carrier-holds-a-car-by-its-wheels.md) | A car carrier holds a car by its four wheels |
| [1645](1645-a-building-site-clears-its-ground.md) | A building site fells a few trees and clears away bins as it begins |
| [1650](1650-a-mission-has-things-to-do-side-by-side.md) | A mission has things to do side by side |
| [1651](1651-who-is-followed-looks-round-and-has-to-see-you.md) | Somebody who is followed looks round, and has to see you |
| [1652](1652-the-server-says-what-a-picture-is-of.md) | The server says what a picture is of |
| [1653](1653-objects-of-a-mission-are-mended-broken-and-defended.md) | Objects of a mission are mended, broken and defended |
| [1654](1654-a-player-directs-the-traffic-of-a-junction.md) | A player directs the traffic of a junction |
| [1655](1655-a-mission-may-have-teams-that-score.md) | A mission may have teams that score |
| [1670](1670-trees-grow-from-a-list-and-the-day.md) | Trees grow from a list and the day |
| [1671](1671-gales-tear-limbs-off.md) | Gales tear limbs off trees |
| [1672](1672-players-sow-beds-and-plant-trees.md) | Players sow beds and plant trees of their own |
| [1680](1680-anything-in-play-is-looked-at-and-changed-by-lines.md) | Anything in play is looked at and changed by lines |
| [1690](1690-quarters-follow-from-the-tiles.md) | Quarters, their yards and their masts are worked out on both sides |
| [1691](1691-a-quarter-loses-what-is-broken-in-it.md) | A quarter loses what is broken in it until somebody mends it |
| [1692](1692-faults-are-kept-with-the-world.md) | Faults of a quarter are kept with the world |
| [1700](1700-a-launcher-hangs-balloons-and-thrusters-on-things.md) | A launcher hangs balloons and thrusters on things |
| [1701](1701-a-waterspout-is-told-once-and-worked-out-by-everybody.md) | A waterspout is told once and worked out by everybody |
| [1710](1710-help-at-the-stick-goes-through-the-wing-and-can-be-turned-off.md) | Help at the stick goes through the wing, and can be turned off |
| [1711](1711-keys-turn-a-wheel-little-by-little.md) | Keys turn a car's wheel little by little |
| [1712](1712-what-floats-and-leans-loses-speed-as-it-turns.md) | Boats and bikes lean into a turn, and boats lose speed in it |
| [1713](1713-the-view-tilts-with-the-road.md) | The view tilts with the road and goes back at speed |
| [1720](1720-experiments-are-described-in-a-text-file.md) | An experiment on the town is a text file, and its results are tables |
| [1721](1721-what-an-experiment-changes-in-the-town.md) | What an experiment changes in the town is a rule or a happening |
| [1730](1730-what-is-shouted-never-promises-a-key.md) | What is shouted never promises what a key does not do |
| [1740](1740-an-eighth-library-of-models.md) | An eighth library of models, for bars, roofs, tables and where goods come in |
| [1741](1741-roofs-and-shop-doors-are-furnished-from-the-tile.md) | Roofs and shop doors are furnished from the tile, not in it |
| [1742](1742-graves-keep-clear-of-tombs.md) | Graves keep clear of whatever stands among them |
| [1750](1750-a-diving-board-is-a-spring-with-one-rider.md) | A diving board is a spring with one rider |
| [1751](1751-what-is-tried-on-is-seen-and-not-owned.md) | What is tried on is seen by all and not owned |
| [1752](1752-dirt-is-in-the-strength-of-a-cars-paint.md) | Dirt is in the strength of a car's paint |
| [1753](1753-car-washes-stand-where-a-car-can-drive-through.md) | Car washes stand where a car can drive through |
| [1754](1754-traffic-follows-the-day-of-the-week.md) | Traffic follows the day of the week, and mended lanes stay dark |
| [1755](1755-the-air-is-worked-out-from-traffic-sun-and-smoke.md) | The air is worked out from traffic, sun and smoke |
| [1760](1760-what-is-soon-over-comes-before-a-bicycle-too.md) | What is soon over comes before a bicycle too |
| [1761](1761-the-eye-opens-under-low-cloud.md) | The eye opens under low cloud, and only once for a shade |
| [1762](1762-low-tops-under-a-roof-are-stood-on.md) | Low tops under a roof are stood on |
| [1780](1780-a-bar-is-heard-by-its-guests.md) | Bars, quarters and machines are heard by what is seen of them |
| [1790](1790-what-somebody-leaves-in-the-middle-of-goes-back-to-the-others.md) | What somebody leaves in the middle of goes back to the others |
| [1800](1800-what-lies-below-follows-from-a-geologic-map.md) | What lies below the ground follows from a geologic map and from how the ground lies |
| [1801](1801-digging-meets-what-lies-below.md) | Digging meets what lies below |
| [1802](1802-slides-and-roots-depend-on-soil-and-rock.md) | Landslides and roots depend on soil and rock |
| [1810](1810-a-waterspout-throws-a-helicopter-about.md) | A waterspout throws a helicopter about |
| [1811](1811-what-stands-for-good-asks-for-little-ground.md) | What stands for good asks for little ground |
| [1820](1820-ramps-join-the-floors-of-a-garage.md) | Ramps join the floors of a garage |
| [1821](1821-swimmers-are-drawn-and-not-sent.md) | Swimmers and surfers are worked out by each viewer |
| [1822](1822-cars-burn-by-a-case-each.md) | Cars that lose fuel and burn |
| [1823](1823-crews-close-a-place-off.md) | Crews close a place off with tape |
| [1830](1830-a-ninth-library-of-models.md) | A ninth library of models, for the insides of shops, garages, halls and drains |
| [1831](1831-the-floors-of-rooms-are-furnished-from-the-building.md) | Shop floors, garages, halls of flats, ceilings and drains are furnished from what is there |
| [1840](1840-who-crosses-a-junction-together.md) | Cars whose ways do not cross go through a junction together |
| [1841](1841-drivers-go-somewhere.md) | Drivers go somewhere, by the way that takes the least time |
| [1850](1850-a-court-is-a-bay-of-the-outline.md) | A court is a bay of a building's outline |
| [1851](1851-outdoor-steps-climb-with-the-ground.md) | Outdoor steps climb with the ground |
| [1852](1852-houses-on-hills-have-stilts-or-stepped-foundations.md) | Houses on hills have stilts or stepped foundations |
| [1860](1860-somebody-is-brought-somewhere-under-protection.md) | Somebody is brought somewhere under protection |
| [1861](1861-the-badly-hurt-choose-how-they-go-on.md) | The badly hurt choose how they go on |
| [1862](1862-things-remember-whose-they-are.md) | Things remember whose they are, and the police look for them |
| [1863](1863-a-place-to-practise-is-a-scenario.md) | A place to practise in is a scenario |
| [1870](1870-a-part-of-a-bridge-falls-as-a-change-to-the-map.md) | A part of a bridge falls as a change to the map |
| [1871](1871-the-larger-streets-have-sewers.md) | Under the larger streets lie sewers, and under the others storm drains |
| [1872](1872-who-meets-on-a-lawn-is-not-of-the-crowd.md) | Who meets on a lawn is not one of the crowd |
| [1830](1830-a-ninth-library-of-models.md) | A ninth library of models, for the insides of shops, garages, halls and drains |
| [1831](1831-the-floors-of-rooms-are-furnished-from-the-building.md) | Shop floors, garages, halls of flats, ceilings and drains are furnished from what is there |
| [1880](1880-a-material-says-what-it-is-of.md) | A material says what it is of |
| [1881](1881-cars-near-by-can-be-looked-into.md) | Cars near by can be looked into |
| [1890](1890-instruments-play-in-strides.md) | Instruments play in strides and turn in whole numbers |
| [1891](1891-costly-looks-come-last.md) | What is costly to ask is asked last |
| [1892](1892-corners-of-cut-trees-are-dropped.md) | Corners that only cut trees had are dropped |
| [1893](1893-detail-is-tried-again-on-a-steady-screen.md) | Detail is tried again on a screen that waits for its next picture |
| [1894](1894-what-was-sent-is-gone-through-once.md) | What a client was sent is gone through once |
| [1895](1895-what-is-on-walls-is-made-in-three-steps.md) | What is on a tile's walls is made in three steps |
| [1900](1900-letters-of-another-script-have-a-key.md) | Letters of another script have a key on the board |
| [1901](1901-a-fight-brings-up-the-button-to-guard.md) | A fight brings up the button to guard |
| [1902](1902-a-phone-held-upright-has-room-for-its-words.md) | A phone held upright has room for its words |
| [1910](1910-who-sits-beside-fares-like-who-drives.md) | Who sits beside fares like who drives |
| [1920](1920-troubles-lawns-and-garages-are-heard.md) | Bridges, sewers, lawns, garages and burning cars have sounds of their own |
| [1950](1950-what-is-drawn-in-beds-is-planted-by-the-plot.md) | What is drawn in beds is planted by the plot |
| [1980](1980-a-tenth-library-of-models.md) | A tenth library of models, for hills, yards, great signs and works |
| [1970](1970-goods-on-shelves-can-be-taken.md) | What stands on the shelves of shops can be taken, paid for, stolen and broken |
| [1971](1971-furniture-goes-over.md) | Furniture of halls and shops goes over, and so does what stands loose out of doors |
| [1972](1972-things-are-used-by-kind.md) | What a thing can be used for goes by its kind |
| [2060](2060-large-things-are-as-solid-as-they-look.md) | Large things outdoors are as solid as they look |
| [2061](2061-walkers-go-round-large-things.md) | Walkers go round large things |
