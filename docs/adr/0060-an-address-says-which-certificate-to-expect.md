# 0060: An address says which certificate to expect

Date: 2026-12-25. Status: accepted.

## Context

Sessions are to be encrypted. An encrypted connection is only as good as the
client's knowledge of whom it reached, which on the web comes from a
certificate that an authority vouches for, under a name. Someone who runs a
server at home for friends has neither a name nor such a certificate.
Browsers have an answer: a page may give WebTransport the hash of the
certificate to expect.

## Decision

- `ServerAddress` in `ow-port-net` reads and writes a server's address:
  scheme, machine, port, and after `#sha256=` the hash of its certificate.
- A client given a hash takes that certificate and no other. Without one it
  trusts what the computer trusts.
- A hash that does not read is an error. It is never left out and the
  connection made anyway.
- The scheme is a word to the core. Which transport it means is the
  application's business.

## Consequences

- Whoever has the address from someone they trust knows the server for sure,
  with no authority and no "connect anyway".
- An address with a hash is long, and is copied, not typed.
- A page's own address ends at its first `#`, so a client in a browser has to
  put the two parts together.
