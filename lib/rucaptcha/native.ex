defmodule Rucaptcha.Native do
  @moduledoc false

  mix_config = Mix.Project.config()
  version = mix_config[:version]
  github_url = mix_config[:package][:links]["GitHub"]

  opts = [
    otp_app: :rucaptcha,
    crate: :rucaptcha_nif,
    version: version,
    base_url: "#{github_url}/releases/download/v#{version}",
    targets: ~w(
      aarch64-apple-darwin
      aarch64-unknown-linux-gnu
      x86_64-unknown-linux-gnu
    ),
    nif_versions: ["2.15"],
    mode: Application.compile_env(:rucaptcha, :nif_mode, :release)
  ]

  # Only set when it has to win: a `false` here would shadow the app config this
  # repository uses to force source builds (see config/config.exs).
  opts =
    if System.get_env("RUCAPTCHA_BUILD") in ["1", "true"],
      do: Keyword.put(opts, :force_build, true),
      else: opts

  use RustlerPrecompiled, opts

  @spec create(
          3..7,
          1..10,
          boolean(),
          boolean(),
          boolean(),
          String.t(),
          pos_integer(),
          pos_integer()
        ) ::
          {String.t(), binary()}
  def create(_length, _difficulty, _line, _noise, _circle, _format, _width, _height) do
    :erlang.nif_error(:nif_not_loaded)
  end
end
