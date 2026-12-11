# typstest

> Test your documents like you test your code.

typstest is a testing and linting tool for [Typst](https://typst.app) documents, libraries and templates. It lets a document carry its own quality requirements: unit tests for functions, checks that fail the compile, tests over the document structure, and lint rules for prose and style.

## Status

typstest is at the design stage. Nothing is released yet.

- The `typstest` CLI does not exist.
- The Typst package is not published on Typst Universe.
- The API shown in the documents below is a proposal and will change.

What exists is a proof of concept that checks, against Typst 0.15.1, that the design can be built on the official compiler without forking it.

## What is in this repository

| Path | Content |
|---|---|
| [docs/PRD.jp.md](docs/PRD.jp.md) | Product requirements (Japanese) |
| [docs/usage.jp.md](docs/usage.jp.md) | How the tool is meant to be used, written before the implementation (Japanese) |
| [docs/adr/](docs/adr/) | Design decisions and the reasons behind them (Japanese) |
| [poc/](poc/) | Proof of concept: a prototype Typst package and the tests that exercise it |

## Running the proof of concept

You need Rust and the `typst` CLI 0.15.1 on your `PATH`.

```sh
cd poc
cargo test
```

The first build compiles the Typst compiler and takes several minutes.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.
