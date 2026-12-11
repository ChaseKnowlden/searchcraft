# Searchcraft

Searchcraft is a Rust web app for searching a small, curated collection of links. See [ROADMAP.md](ROADMAP.md) for the project plan.

## Run locally

Install stable Rust with Cargo, then run:

```sh
cargo run --locked
```

Open [the local homepage](http://127.0.0.1:3000). Try **Rust**, **accessibility**, **space**, or **Québec**. To change the listening address or port, set `SEARCHCRAFT_ADDR` to an address such as `127.0.0.1:3001`.

## Project structure

- `src/main.rs` defines the Axum routes and listener configuration.
- `src/pages.rs` renders HTML on the server. Search works with JavaScript disabled.
- `src/search.rs` matches whole words and quoted phrases in the title and summary, then ranks title matches first.
- `data/documents.tsv` contains destination URLs, titles, and original summaries. It also includes an intentional duplicate to exercise deduplication.
- `assets/` contains responsive styles and the optional clear button.

The seed documents are compiled into the binary. This keeps the first milestone runnable as one process without a separate indexing service. Rebuild after changing the collection.

## Query links

Searches use the GET route `/search?q=...`. For example, [search for "space exploration"](http://127.0.0.1:3000/search?q=%22space+exploration%22).
Searchcraft trims surrounding whitespace, keeps the first `q` value, and redirects valid-length requests to a URL containing only the encoded query. The result page and form restore the query from that URL.

Quoted words must appear consecutively and in order within one title or summary. Unquoted words can match either field. Word matching is case-insensitive and treats punctuation as a word boundary. Unmatched or empty quotes return a message with the query ready to edit. The server accepts up to 200 Unicode scalar values after trimming.

## Checks

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```
