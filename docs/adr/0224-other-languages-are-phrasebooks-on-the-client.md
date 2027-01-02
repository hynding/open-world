# 0224: Other languages are phrasebooks on the client

Date: 2026-12-26. Status: accepted.

## Context

The catalogue asks for translations (UIX-07). The words on the screen are written in
about a hundred files, most of them the server's, and put together there with names,
prices and distances. Measures are already turned into other units on the client, from
the finished line.

## Decision

- Every line goes on being written in English. The server never hears of languages, and
  messages between it and clients stay as they are.
- A language is a book of phrases in a text file, `settings/language/es.phrases` for
  Spanish. A phrase has gaps for names and numbers. The client looks each line up as it
  shows it: whole, then a sentence at a time, then a part of a sentence. What fills a gap
  is looked up too.
- What the book does not have stays in English. What players write to each other is never
  looked up.
- The computer's or browser's language is used until the player chooses one. The narrator
  port is told the language of what it reads.

## Consequences

- A new language is a new file and a line in `Language`. A changed line of the game has
  to be changed in the books too, or it is shown in English; nothing fails.
- Phrases are written so that a name in a gap needs no gender or article.
- The radio's talk, place and shop names, and the logs stay in English. Languages written
  from right to left were not laid out; since 0463 they are.
