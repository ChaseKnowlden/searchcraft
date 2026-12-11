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
- `src/search.rs` matches whole words in the title and summary, then ranks title matches first.
- `data/documents.tsv` contains destination URLs, titles, and original summaries. It also includes an intentional duplicate to exercise deduplication.
- `assets/` contains responsive styles and the optional clear button.

The seed documents are compiled into the binary. This keeps the first milestone runnable as one process without a separate indexing service. Rebuild after changing the collection.

## Checks

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```
