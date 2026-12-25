# Open World Earth: controls, interface and accessibility
_Mirrored from the plan document at https://claude.ai/artifact/NE2W6kE6ffBAZZT9mPVWVo on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

Every action is an intent that any device can produce, every control can be remapped, and the interface is defined in the core as data so that each renderer, and the browser, can draw it its own way. This document is one part of the [architecture and roadmap](architecture-and-roadmap.md).

## Default controls by mode

These are starting defaults. All are rebindable, and each mode shows its own prompts.

| Mode | Keyboard and mouse | Gamepad | Touch |
| --- | --- | --- | --- |
| On foot | WASD move, mouse look, Space jump, Shift sprint, Ctrl crouch, E interact, F enter vehicle | Left stick move, right stick look, A jump, stick click sprint, B crouch, X interact, Y enter | Left pad move, drag to look, buttons for jump and interact |
| Climbing | W and S up and down, A and D sideways, Space leap, Ctrl drop | Left stick, A leap, B drop | Pad and two buttons |
| Swimming and diving | WASD move, Space rise, Ctrl dive, Shift fast stroke | Left stick, A rise, B dive, stick click fast | Pad, rise and dive buttons |
| Car and truck | W and S throttle and brake, A and D steer, Space handbrake, C camera, H horn, L lights | Triggers throttle and brake, left stick steer, A handbrake | Tilt or on-screen wheel, pedals |
| Two-wheeler | As car, plus Shift and Ctrl to lean forward and back | As car, plus left stick up and down to lean | As car |
| Boat | As car, with trim on R and V | As car | As car |
| Helicopter | W and S lean, A and D turn, Space climb, C descend, hands off hover | Left stick collective and pedals, right stick cyclic | Two on-screen sticks |
| Sailing dinghy | W hauls the sail in, let go it flies, A and D steer | Right trigger sheet, left stick rudder | One on-screen stick |
| Jet ski | W and S throttle, A and D bars | Triggers throttle, left stick bars | One on-screen stick |
| Plane | W and S throttle, mouse or arrows pitch and roll, A and D rudder, G gear, V flaps | Triggers throttle, left stick pitch and roll, bumpers rudder | Tilt, throttle slider |
| Parachute and wingsuit | W and S pitch, A and D turn, Space deploy or flare | Left stick, A deploy or flare | Tilt, one button |
| Jetpack | Space thrust, Ctrl descend, WASD direction | Right trigger thrust, left stick direction | Thrust button and pad |
| Grappling hook | Right mouse aim, left mouse fire, scroll reel in and out, Q release | Left trigger aim, right trigger fire, bumpers reel | Tap target, reel slider |
| Items and equipment | 1 to 9 quick slots, Tab item wheel, mouse buttons use, R secondary, G drop | D-pad slots, bumper wheel, triggers use | Slot bar |
| World viewer and map | Drag pan, scroll zoom, right drag tilt and rotate, double click fly to | Sticks pan and rotate, triggers zoom | Pinch, drag, two-finger rotate |
| Menus | Arrows, Enter, Esc, mouse | D-pad, A, B | Tap |

## Input features

| Feature | Sub-features | Phase |
| --- | --- | --- |
| Devices | Keyboard, mouse, gamepads, touch, steering wheels and pedals, flight sticks, motion sensors | 3, wheels and sticks 4 |
| Remapping | Every action, per mode, per device; saved profiles; conflict warnings | 3 |
| Sensitivity and curves | Dead zones, response curves, inversion, per mode | 3 |
| Assists | Steering stabilisation, braking help, flight auto-level, aim help, auto-climb | 4 |
| Context prompts | Shows the right key or button for the device in use, switching instantly | 3 |
| Haptics | Gamepad rumble for surfaces, impacts and engines, through a port | 4 |

## Interface features

| Feature | Sub-features | Phase |
| --- | --- | --- |
| Play display | Minimap, compass, health, stamina, air, fuel, speed, altitude, each shown only when relevant | 3 |
| Interaction prompts | Nearest actions with their controls; hold or press | 3 |
| Inventory and equipment | Grid and quick slots, item details, drag and drop | 4 |
| Map screen | The world viewer with markers, routes, search and layers | 3 |
| In-world phone | Map, messages, contacts, camera, weather, news, services | 4 |
| Shops | Browse, compare, buy, sell, try on | 4 |
| Conversation | Choices, subtitles, speaker names | 4 |
| Character appearance | Body, face, hair, clothing | 4 |
| Cameras | First person, third person, vehicle views, cinematic, free camera | 3 |
| Photo mode and replay | Pause, free camera, lens settings, time of day; replay from the event log | 4 |
| Settings | Graphics tier, controls, sound, accessibility, rule sets, language | 3 |
| Onboarding | Short prompts on first use of each mode, a practice area, a control reference | 4 |
| Notifications | Events nearby, messages, objectives, warnings | 4 |
| Multiplayer | Player list, chat, voice indicators, invitations | 6 |

## Accessibility

The plan follows the public [Xbox Accessibility Guidelines](https://learn.microsoft.com/en-us/gaming/accessibility/guidelines) and the Game Accessibility Guidelines.

| Need | Features |
| --- | --- |
| Motor | Full remapping, hold or toggle for every held action, one-handed presets, adjustable timing, assists, no rapid presses required |
| Vision | Text size, high contrast interface, colour-blind safe palettes, menu narration, zoom, strong outlines on interactive objects |
| Hearing | Subtitles with speaker names, captions for important sounds with direction, separate volume controls, mono audio |
| Cognitive | Clear objectives, reminders, adjustable game speed, a log of recent prompts, simple language |
| Comfort | Field of view, camera shake and motion blur switches, a fixed horizon option, flashing effects off |

## Design

- **Intents.** The platform port maps device input to intents. The core never sees a key or a button.
- **Interface as a model.** The core publishes what should be shown as plain data. The render adapter draws it. In a browser the same data can be drawn with web page elements, which gives native text, input methods and screen reader support.
- **Units and language.** Metric or imperial units and all text come from language files. Layout allows for long words and right-to-left scripts.
- **Screen shapes.** Layout adapts from a phone browser to an ultrawide monitor, with safe margins.

## Edge cases

- Plugging in or picking up another device switches prompts without a menu.
- Changing mode mid-press, such as leaving a car while braking, must not leave an action stuck on.
- Browsers require a click before capturing the mouse or playing sound, and can drop mouse capture at any time.
- Some keyboards cannot register certain keys together, so defaults avoid risky combinations.
- Text entry must work with input methods for languages that compose characters.
- Opening a menu in multiplayer does not pause the world.

## Decisions

- **Touch.** The world viewer works with touch from phase 2, since it is light. Full touch play on phones and tablets is a phase 7 goal. Intents make this an added mapping, not a redesign.
- **Virtual reality.** Not in the eight phases. An extended reality port is reserved, and camera rigs are written so a two-eye view can be added.
- **Languages.** English first, with all text in language files from phase 0. Spanish is the second language.
