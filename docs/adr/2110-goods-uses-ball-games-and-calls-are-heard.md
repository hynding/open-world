# 2110: Goods, things in use, games on fields and phone calls have sounds of their own

Date: 2027-01-02. Status: accepted.

## Context

Goods on shelves, furniture that is knocked over, some ninety things in halls and streets that do
something, soccer, baseball, burning craft and phone calls came with borrowed sounds. A mug that
fell broke like a wall, a loaf of bread bounced like a ball, a church organ played a piano, a
treadmill turned like a wrench, a goal had no net, and a phone that rang for minutes sounded as if
somebody had written to it once. Whoever rang up said nothing that could be heard as a voice on a
line.

## Decision

Records 1590, 1780 and 1920 stay the rule: what happens in a moment is told by the server, and what
goes on is worked out by each client from what it is shown.

- **What a thing is says how it sounds**, in one place: `play/server/heard_of.rs`. Goods go by what
  they break as, and by the words in their names where they do not break. Things in use go by their
  model, not only by what one does with them.
- **Who only looks at something makes no sound**: a map on a wall, a globe, a model of a town. A
  machine that sells nothing only beeps, and who is out of breath lifts nothing.
- **Furniture goes over with the energy of its fall**, and lands as what it is made of.
- **Games tell more of what happens**: a touch of the ball, a bounce, a swing at nothing, and who
  wants the ball. None of it draws a random number, so that games go as they did.
- **Voices on a field come from who calls.** There is no umpire to be seen, so the call comes from
  behind the plate.
- **A phone that rings has a tune, and a message a buzz.** Somebody on the phone has the voice that
  belongs to their number, made narrow as on a line. The noise carries how high it is, as nobody
  stands there from whom a client could tell. Who rings up first hears it ring at the other end.
- **A hull that goes down is said anew each second**, as is the bell in the cockpit of somebody who
  flies an aircraft that burns.
- **The line for a fire on a vehicle says "something burning"**, as boats and aircraft burn too.

## Consequences

- Fifty-seven kinds of noise are new at the end of the list, so play messages change their version.
  There is room for some ninety more in the byte that they are numbered with.
- A new item without `breaks` is taken for cardboard or plastic, unless a word in its name says more.
- A new thing to use is heard as the most usual thing of its use until it is given a line of its own.
- Tape of the police and of ambulance crews needed nothing: clients hear any tape that is put up.
- Tennis, basketball and volleyball keep the ball they share.
