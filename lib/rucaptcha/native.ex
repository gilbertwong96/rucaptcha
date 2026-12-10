defmodule Rucaptcha.Native do
  @moduledoc false

  use Rustler,
    otp_app: :rucaptcha,
    crate: :rucaptcha_nif,
    mode: Application.compile_env(:rucaptcha, :nif_mode, :release)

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
