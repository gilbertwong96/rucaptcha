defmodule Rucaptcha.MixProject do
  use Mix.Project

  @version "0.1.0"
  @source_url "https://github.com/gilbertwong96/rucaptcha"
  @cargo_manifest "native/rucaptcha_nif/Cargo.toml"

  def project do
    [
      app: :rucaptcha,
      version: @version,
      elixir: "~> 1.16",
      start_permanent: Mix.env() == :prod,
      deps: deps(),
      description: "Captcha image generator powered by a Rust NIF",
      package: package(),
      docs: docs(),
      test_coverage: [tool: ExCoveralls],
      dialyzer: [plt_add_apps: [:ex_unit]],
      aliases: aliases()
    ]
  end

  def application do
    [extra_applications: [:logger]]
  end

  def cli do
    [
      preferred_envs: [
        ci: :test,
        "ci.linux": :test,
        coveralls: :test,
        "coveralls.json": :test
      ]
    ]
  end

  defp deps do
    [
      {:credo, "~> 1.7", only: [:dev, :test], runtime: false},
      {:dialyxir, "~> 1.4", only: [:dev, :test], runtime: false},
      {:ex_dna, "~> 1.5", only: [:dev, :test], runtime: false},
      {:ex_slop, "~> 0.4", only: [:dev, :test], runtime: false},
      {:reach, "~> 2.2", only: [:dev, :test], runtime: false},
      {:vibe_kit, "~> 0.1", only: [:dev, :test], runtime: false},
      {:rustler_precompiled, "~> 0.10"},
      {:rustler, "~> 0.38", optional: true, runtime: false},
      {:ex_doc, "~> 0.40", only: :dev, runtime: false},
      {:excoveralls, "~> 0.18", only: [:dev, :test], runtime: false}
    ]
  end

  defp package do
    [
      name: "rucaptcha",
      licenses: ["MIT"],
      files: ~w(
        lib
        native/rucaptcha_nif/Cargo.toml
        native/rucaptcha_nif/Cargo.lock
        native/rucaptcha_nif/build.rs
        native/rucaptcha_nif/fonts
        native/rucaptcha_nif/src
        checksum-*.exs
        mix.exs
        README.md
        CHANGELOG.md
        LICENSE
      ),
      links: %{"GitHub" => @source_url}
    ]
  end

  defp docs do
    [
      main: "Rucaptcha",
      extras: ["README.md", "CHANGELOG.md"],
      source_ref: "v#{@version}",
      source_url: @source_url
    ]
  end

  defp aliases() do
    [
      ci: elixir_checks() ++ rust_checks() ++ rust_tests(),
      "ci.linux": elixir_checks() ++ rust_checks()
    ]
  end

  defp elixir_checks() do
    [
      "compile --warnings-as-errors",
      "format --check-formatted",
      "test",
      "credo --strict",
      "dialyzer",
      "ex_dna --max-clones 0",
      "reach.check --arch --smells"
    ]
  end

  defp rust_checks() do
    [
      "cmd -- cargo fmt --manifest-path #{@cargo_manifest} --check",
      "cmd -- cargo clippy --manifest-path #{@cargo_manifest} --all-targets -- -D warnings"
    ]
  end

  # A NIF unit test binary links as an executable, and Linux refuses to resolve
  # the erl_nif symbols that only exist inside the BEAM host at load time.
  defp rust_tests() do
    ["cmd -- cargo test --manifest-path #{@cargo_manifest}"]
  end
end
