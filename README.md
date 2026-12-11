# Rucaptcha

[![CI](https://github.com/gilbertwong96/rucaptcha/actions/workflows/ci.yml/badge.svg)](https://github.com/gilbertwong96/rucaptcha/actions/workflows/ci.yml)
[![codecov](https://codecov.io/gh/gilbertwong96/rucaptcha/graph/badge.svg)](https://codecov.io/gh/gilbertwong96/rucaptcha)
[![Hex.pm](https://img.shields.io/hexpm/v/rucaptcha.svg)](https://hex.pm/packages/rucaptcha)
[![Hexdocs.pm](https://img.shields.io/badge/hexdocs.pm-rucaptcha-6e4a7e.svg)](https://hexdocs.pm/rucaptcha)
[![Elixir](https://img.shields.io/badge/elixir-1.16+-purple.svg)](https://elixir-lang.org)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://opensource.org/licenses/MIT)

Captcha image generator for Elixir, drawn by a Rust NIF.

A port of [huacnlee/rucaptcha](https://github.com/huacnlee/rucaptcha) without the Rails parts:
no cache store, no session, no routes. It renders the image and hands back the text, and where
you keep that text is up to you.

## At a glance

| | |
| --- | --- |
| Formats | PNG, JPEG, WebP |
| Runtime dependencies | `rustler_precompiled`, a verified precompiled NIF |
| Elixir / Rust | 1.16+ / 1.91+ when compiling the crate |
| Rendering | in-process Rust NIF, nothing external to run |
| Typical call | ~135 µs for a 220x70 PNG |
| Output size | 6.9 KB PNG, 46 KB with noise |

## Installation

```elixir
def deps do
  [
    {:rucaptcha, "~> 0.1.0"}
  ]
end
```

The NIF arrives precompiled and is verified against the checksums shipped with the package, so no
Rust toolchain is needed to install it. Binaries are published for:

| Target | Platform |
| --- | --- |
| `aarch64-apple-darwin` | macOS on Apple silicon |
| `aarch64-unknown-linux-gnu` | Linux on arm64 |
| `x86_64-unknown-linux-gnu` | Linux on x86-64 |
| `x86_64-pc-windows-msvc` | Windows on x86-64 |

The Linux binaries are linked against glibc 2.28, the oldest one still shipping in a supported
distribution (RHEL 8), so they run on every distribution that is not end of life yet. The macOS one
needs macOS 11. Anything older has to build from source.

Anywhere else — or to change the Rust side — build from source. Add `rustler` to your own deps and
force the build:

```elixir
{:rustler, "~> 0.38", optional: true}
```

```sh
RUCAPTCHA_BUILD=true mix compile
```

Source builds run in release mode. Set `config :rucaptcha, nif_mode: :debug` while working on the
Rust side if you would rather not wait for the optimiser.

## Usage

```elixir
captcha = Rucaptcha.generate()

captcha.text    # "k7m2x"
captcha.image   # binary
captcha.format  # :png
```

Store `captcha.text` wherever your app keeps short lived data, then compare on submit:

```elixir
def captcha_image(conn, _params) do
  captcha = Rucaptcha.generate()

  conn
  |> put_session(:captcha, captcha.text)
  |> put_resp_content_type(Rucaptcha.content_type(captcha))
  |> put_resp_header("cache-control", "no-store")
  |> send_resp(200, captcha.image)
end

def submit(conn, %{"captcha" => input}) do
  if String.downcase(input) == get_session(conn, :captcha) do
    # ...
  end
end
```

## Options

Every option can be passed to `generate/1` or set globally:

```elixir
# config/config.exs
config :rucaptcha, length: 5, difficulty: 3
```

Options given to `generate/1` win over the global ones.

| Option           | Values                     | Default |
| ---------------- | -------------------------- | ------- |
| `:length`        | `3..7`                     | `5`     |
| `:difficulty`    | `1..10`                    | `3`     |
| `:line`          | boolean                    | `true`  |
| `:noise`         | boolean                    | `false` |
| `:circle`        | boolean                    | `true`  |
| `:format`        | `:png`, `:jpeg`, `:webp`   | `:png`  |
| `:case_sensitive`| boolean                    | `false` |
| `:size`          | preset or `{width, height}`| `:default` |

Invalid options raise `ArgumentError`.

## Sizes

| Preset     | Pixels  |
| ---------- | ------- |
| `:default` | 220x70  |
| `:narrow`  | 200x70  |
| `:compact` | 200x50  |
| `:small`   | 150x50  |
| `:large`   | 300x100 |

Pass a tuple for anything else:

```elixir
Rucaptcha.generate(size: {260, 80})
```

Width is `64..1024` and height `32..512`. Characters are scaled from the height, so a wide short
canvas packs them together and a tall one stretches them.

## Performance

Measured on an Apple M1 Pro with a release build, mean of 1,500 generations:

| Call | Time | Image |
| --- | --- | --- |
| `generate()` — 220x70 PNG | 135 µs | 6.9 KB |
| `generate(noise: true)` | 242 µs | 46 KB |
| `generate(format: :jpeg)` | 273 µs | 6.8 KB |
| `generate(format: :webp)` | 223 µs | 5.5 KB |
| `generate(size: :large)` — 300x100 | 206 µs | 11.9 KB |

Inside the NIF a default call is about 105 µs: 63 µs drawing, 24 µs encoding, the rest is the
boundary and buffer allocation. Noise is expensive on both sides — the grain roughly doubles the
entropy of the image, so the encoder goes from 24 µs to 61 µs on top of the 48 µs spent sampling
it.

## How it works

- **Draw, then encode.** Each call renders into its own RGBA buffer and encodes it once. The NIF is
  a pure function: concurrent calls share only the read-only fonts and quantile tables.
- **Glyph masks are cached per generation.** A character is drawn two or three times per captcha
  and the offsets often repeat, so a rasterized coverage mask is keyed by the exact scale, reused
  within that generation, and blended with integer arithmetic instead of `imageproc`'s float path.
- **PNG uses the Paeth filter and fdeflate.** Paeth is twice as fast as the adaptive filter `image`
  picks by default and costs a couple of percent in size. `CompressionType::Fast` routes to
  fdeflate, measured at four times the speed of libdeflate and eight times that of zlib-rs here.
- **JPEG forces 4:4:4.** The default 4:2:0 subsampling smears the thin interference lines the
  captcha leans on.
- **Grain comes from a quantile table.** One 32-bit word per pixel feeds three channel deltas taken
  from a table of exact normal quantiles, so no transform is computed per pixel.

## FAQ

**Do I need Rust to install it?**
No. The NIF is published precompiled for the four targets above and checked against the
checksums shipped with the package. Only unsupported targets, or a change to the Rust side,
need a toolchain.

**Can I use it with Phoenix?**
Yes, and there is nothing Phoenix specific about it. Render the image in a controller as shown
above and keep the text in the session or your own store.

**Why presets instead of arbitrary sizes?**
The characters are sized from the canvas height, so an arbitrary canvas can clip them or leave them
floating in a corner. The presets cover the common layouts; `{width, height}` is there when you
need something else.

**Does `difficulty` do anything without `noise: true`?**
No. It only scales the noise layer.

**Is the returned text case sensitive?**
By default it is downcased. Pass `case_sensitive: true` to keep the drawn case, and compare
accordingly.

**Can many processes generate captchas at the same time?**
Yes. The NIF holds no mutable state between calls, so calls run on separate schedulers without
contending.

**What exactly does `generate/1` return?**
A `%Rucaptcha.Captcha{text: text, image: binary, format: :png | :jpeg | :webp}`. Use
`Rucaptcha.content_type/1` to get the matching MIME type.

## Current limitations

- Only the four targets above get a precompiled binary. macOS on Intel and musl need
  `RUCAPTCHA_BUILD=true` and a Rust toolchain.
- Characters scale from the canvas height, so a tall canvas stretches them, and the interference
  ellipses keep a fixed radius, so they look small on very large canvases.
- The glyph mask cache lives for one generation. A process-wide cache measured 29% hits against
  the 27% the per-call cache already gets, and needed megabytes of masks to do it.
- `difficulty` above ~6 with `noise: true` is heavy grain. The default of 3 is tuned for OCR
  resistance; higher values are noisier, not more secure.

## Development

```sh
mix deps.get
mix ci
```

`mix ci` is the full gate: warnings as errors, format check, tests, Credo (with ExSlop), Dialyzer,
ExDNA, Reach, then `cargo fmt --check`, `cargo clippy -D warnings` and `cargo test` for the NIF.

On Linux, where a Rust test binary cannot resolve the `erl_nif` symbols, use `mix ci.linux`; the NIF
itself is still exercised by `mix test`.

This repository forces source builds through `config/config.exs`, so a change under `native/` is
what the tests run.

Precompiled NIFs come from the `Release` workflow, started by hand with `workflow_dispatch`: it
builds the three targets, regenerates `checksum-Elixir.Rucaptcha.Native.exs`, commits it, tags
`vX.Y.Z`, and opens a GitHub release with the archives. Publishing to Hex stays manual afterwards:
bump `@version`, then `mix hex.publish` from a machine authenticated with `mix hex.user auth`. No
Hex credentials live in CI.

## Security

All image captchas can be solved by OCR eventually. As the original project puts it, the observed
success rate is under 5%, which is still enough to get through in volume. Pair it with IP rate
limiting, or use a commercial captcha service for high value flows.

## License

MIT. The bundled fonts (Fuzzy Bubbles, Handlee) are licensed under the SIL Open Font License 1.1,
see `native/rucaptcha_nif/fonts/LICENSE-*.txt`.
