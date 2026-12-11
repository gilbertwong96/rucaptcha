# Rucaptcha

[![CI](https://github.com/gilbertwong96/rucaptcha/actions/workflows/ci.yml/badge.svg)](https://github.com/gilbertwong96/rucaptcha/actions/workflows/ci.yml)

Captcha image generator for Elixir, drawn by a Rust NIF.

A port of [huacnlee/rucaptcha](https://github.com/huacnlee/rucaptcha) without the Rails parts:
no cache store, no session, no routes. It renders the image and gives you the text, you decide
where to keep it.

## Installation

```elixir
def deps do
  [
    {:rucaptcha, "~> 0.1.0"}
  ]
end
```

The crate is compiled when the dependency is compiled, so a Rust toolchain is required on the
build machine. It is built in release mode; set `config :rucaptcha, nif_mode: :debug` while working
on the Rust side if you would rather not wait for the optimiser.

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

Sizes:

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

Width is `64..1024` and height `32..512`. Characters are scaled from the height,
so a wide short canvas packs them together and a tall one stretches them.

`:difficulty` only scales the noise layer, so it does nothing unless `:noise` is on.
`:case_sensitive` is about the returned text: when `false` it is downcased.

Invalid options raise `ArgumentError`.

## Development

```sh
mix deps.get
mix ci
```

`mix ci` is the full gate: warnings as errors, format check, tests, Credo (with
ExSlop), Dialyzer, ExDNA, Reach, then `cargo fmt --check`, `cargo clippy -D
warnings` and `cargo test` for the NIF.

On Linux, where a Rust test binary cannot resolve the `erl_nif` symbols, use
`mix ci.linux`; the NIF itself is still exercised by `mix test`.

## Security

All image captchas can be solved by OCR eventually. As the original project puts it, the observed
success rate is under 5%, which is still enough to get through in volume. Pair it with IP rate
limiting, or use a commercial captcha service for high value flows.

## License

MIT. The bundled fonts (Fuzzy Bubbles, Handlee) are licensed under the SIL Open Font License 1.1,
see `native/rucaptcha_nif/fonts/LICENSE-*.txt`.
