# libeuphoria-recall

The part of Libeuphoria that decides which notes matter, without a database, files or an embedding model. Bring notes from
wherever they are kept; get back their order. The vault, the CLI and servers with their own storage use the same code.

```rust
use libeuphoria_recall::{rank, Note};

let notes = [
    Note { id: "1", text: "Lives in Dubai", ..Note::default() },
    Note { id: "2", text: "Allergic to nuts", pinned: true, ..Note::default() },
];
assert_eq!(rank(&notes, "a flight from Dubai"), [1, 0]); // pinned first, then by fit
```

`rank` fuses two rankings by place (RRF, k = 60): BM25 over words, and overlap of letter triples, which finds
"vegetarian" from "vegetables". Repetition adds at most half and age halves a match every 69 days, as in the vault's own
search. Arabic spelling variants are folded. Equal notes always come in the same order. It works **within** one language.

On this repository's own frozen questions it puts a right note first for 16 of 20 and 7 of 10, and among the first three for
18 of 20 and 10 of 10. The vault's keyword search gets 18 and 9 first, 19 and 9 among three. Those notes are long English
documents; use the vault's search for such, and this for short notes in your own storage.

## Jev

[Jev](https://docs.typesafe.ai) answers yes-or-no questions with a probability. `jev::Picking` asks it about each note in
one request, which finds notes by meaning and **across** languages.

By default this crate only builds requests and reads answers, so async servers can send them with their own client,
limits and logging. The `client` feature adds a small blocking client.

- Note text and the query leave the machine when Jev is asked. Nothing else here sends anything.
- The cut-offs (`FITS_FROM`, `NOTEWORTHY_FROM`) are starting points, not calibrated results. Try them on your own data, and
  again when you change the pinned model version.
- Every use has to work without an answer. Fall back to the order from `rank`.
