# rucaptcha

Captcha image generator: a Rust NIF renders and encodes the image, Elixir owns
the public API and option validation.

## Layout

- `lib/rucaptcha.ex` - public API (`generate/1`, `validate/1`, `valid?/1`)
- `lib/rucaptcha/config.ex` - option normalization and range validation
- `lib/rucaptcha/native.ex` - NIF stubs
- `lib/rucaptcha/native.ex` - the NIF entry point, precompiled or built from source
- `native/rucaptcha_nif/src/captcha.rs` - drawing and encoding
- `native/rucaptcha_nif/src/lib.rs` - NIF entry points
- `native/rucaptcha_nif/fonts/` - embedded fonts

Elixir validates options before they reach the NIF; the Rust side clamps as a
last resort, so a direct NIF call cannot panic.

The package ships precompiled NIFs (`rustler_precompiled`) with checksums in
`checksum-Elixir.Rucaptcha.Native.exs`. This repository builds from source
because `config/config.exs` sets `force_build`; consumers download instead
unless they set `RUCAPTCHA_BUILD=1`.

## Commands

```sh
mix deps.get
mix ci
```

`mix ci` runs the Elixir gate (compile with warnings as errors, format, tests,
Credo, Dialyzer, ExDNA, Reach) followed by the Rust gate (`cargo fmt --check`,
`cargo clippy -D warnings`, `cargo test`).

On Linux use `mix ci.linux`, which drops only `cargo test`. A Rust test binary
links as an executable, and the `erl_nif` symbols it references exist only
inside the BEAM host, so the loader rejects it there.

Individual steps:

```sh
mix test
mix credo --strict
cd native/rucaptcha_nif && cargo test
```

## Style

- No `any`-style escapes: invalid options raise `ArgumentError` with a message
  naming the offending value.
- Tests assert on decoded image properties (size, channels, alpha), not on
  fixture files.
- Keep the Rust drawing code dependency-light; the encoder choice is deliberate
  (PNG paeth, JPEG 4:4:4 via `jpeg-encoder`).
- Before swapping a codec, measure it: fdeflate (what `CompressionType::Fast`
  uses) already compresses the 220x70 canvas in 15 us, against 68 us for
  libdeflater level 1 and 117 us for zlib-rs level 1.

## VibeKit quality gate

`mix ci` is the full validation suite; the project keeps VibeKit's strict
defaults (warnings as errors, Credo + ExSlop, Dialyzer, ExDNA, Reach).
