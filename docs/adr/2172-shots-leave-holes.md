# 2172: Shots leave holes

- Status: accepted
- Date: 2027-01-02

## Context

Since record 2055 something fast goes through a fence and the side of a car, and nothing showed it.

## Options

1. Cut holes in the meshes of fences and vehicles: true holes, and every client makes those meshes
   again at each shot.
2. Lay a small model of a hole with a torn rim on the surface where the shot goes in and where it
   comes out.

## Decision

The second. A hole in a fence is a thing in the world like a mark of paint. A hole in a vehicle
says which vehicle and where on it (`CarriedAt::Hull`), and each client puts it on the vehicle as
it draws it, so that it never trails behind the car the player drives. The server knows the vehicle
only by the boxes that others bump into, which lie some centimetres under the paint, so the client
lays the hole on the painted sheet it finds there, once for each hole and each new dent. Hedges show none: their
leaves close. A hole goes when the fence falls, when the vehicle is mended or gone, after
`shot.holes_s`, and when there are more than 80.

## Consequences

- One cannot look through a hole.
- Messages of play changed: a thing can be fast on a vehicle, and the library has one model more.
- Holes are not saved.
