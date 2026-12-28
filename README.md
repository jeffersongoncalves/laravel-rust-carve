![Laravel Rust Carve](banners/laravel-rust-carve.png)

# Laravel Rust Carve

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-carve?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-carve/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-carve/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-carve/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-carve?style=flat-square)](LICENSE.md)

[Carve](https://markup-carve.github.io/carve/) markup for [Laravel for Rust](https://laravel.com/rust/docs): named render profiles, a validation rule (preset, strict, lint, max length) and a plain-text excerpt.

A Rust take on [markup-carve/laravel-carve](https://github.com/markup-carve/laravel-carve), built on [carve-lang](https://crates.io/crates/carve-lang) (carve-rs), the base of [filament-carve](https://github.com/jeffersongoncalves/filament-carve). Same design as [laravel-go-carve](https://github.com/jeffersongoncalves/laravel-go-carve).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
jeffersongoncalves-laravel-rust-carve = "0.1"
```

```rust
use laravel_rust_carve::CarveServiceProvider;

providers.add(CarveServiceProvider::new());
```

## Configuration

| Env | Default | Meaning |
|---|---|---|
| `CARVE_DEFAULT_PROFILE` | `default` | Profile used when none is named |

Profiles are carve-lang `RenderOptions` by name. Out of the box: `default` (raw HTML escaped), `comment` (the comment preset: headings, images and raw blocks degrade to text) and `trusted` (raw HTML allowed: only for content you trust).

```rust
use laravel_rust_carve::{HeadingIds, RenderOptions};

let mut docs = RenderOptions::default();
docs.heading_ids = HeadingIds::AsciiLower;
providers.add(CarveServiceProvider::new().profile("docs", docs));
```

## Usage

```rust
use laravel_rust_carve::{Carve, Error, Rule};

async fn show(carve: Inject<Carve>) -> laravel::Result<String> {
    let html = carve.render(&post.body, None)?;              // default profile
    let html = carve.render(&comment.body, Some("comment"))?;
    let text = carve.plain_text(&post.body)?;                 // table cells, excerpts
    let findings = carve.lint(&post.body)?;                   // such as Markdown's **bold**
    // ...
}

match carve.validate(&input, &Rule {
    preset: Some("comment".into()),
    strict: true,
    lint: true,
    max_length: 5000,
}) {
    Err(Error::Invalid { reason }) => { /* show reason next to the field */ }
    other => other?,
}
```

`validate` accepts empty source. `preset` refuses markup the preset doesn't allow, `strict` any parse or render warning, `lint` any lint finding. `Carve::new(CarveConfig::default())` gives the service outside the framework.

## Errors

Every call returns `Err`: `UnknownProfile`, `Invalid { reason }` (validation) or `Engine` (carve-lang refused). Not ported: the render cache, the Eloquent cast and Blade directives.

## Testing

```bash
cargo test
```

## License

MIT. See [LICENSE.md](LICENSE.md).
