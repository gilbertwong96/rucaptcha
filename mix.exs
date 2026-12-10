defmodule Rucaptcha.MixProject do
  use Mix.Project

  @version "0.1.0"
  @source_url "https://github.com/gilbertwong96/rucaptcha"

  def project do
    [
      app: :rucaptcha,
      version: @version,
      elixir: "~> 1.16",
      start_permanent: Mix.env() == :prod,
      deps: deps(),
      description: "Captcha image generator powered by a Rust NIF",
      package: package(),
      docs: docs()
    ]
  end

  def application do
    [extra_applications: [:logger]]
  end

  defp deps do
    [
      {:rustler, "~> 0.38", runtime: false},
      {:ex_doc, "~> 0.40", only: :dev, runtime: false}
    ]
  end

  defp package do
    [
      name: "rucaptcha",
      licenses: ["MIT"],
      files: ~w(
        lib
        native/rucaptcha_nif/Cargo.toml
        native/rucaptcha_nif/build.rs
        native/rucaptcha_nif/fonts
        native/rucaptcha_nif/src
        mix.exs
        README.md
        LICENSE
      ),
      links: %{"GitHub" => @source_url}
    ]
  end

  defp docs do
    [
      main: "Rucaptcha",
      source_ref: "v#{@version}",
      source_url: @source_url
    ]
  end
end
