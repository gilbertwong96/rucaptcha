defmodule Rucaptcha.ConfigAppEnvTest do
  use ExUnit.Case, async: false

  alias Rucaptcha.Config

  setup do
    previous = Application.get_all_env(:rucaptcha)

    on_exit(fn ->
      for {key, _value} <- Application.get_all_env(:rucaptcha) do
        Application.delete_env(:rucaptcha, key)
      end

      for {key, value} <- previous do
        Application.put_env(:rucaptcha, key, value)
      end
    end)
  end

  test "application config fills the options that are not given" do
    Application.put_env(:rucaptcha, :length, 7)
    Application.put_env(:rucaptcha, :format, :webp)

    config = Config.new()

    assert config.length == 7
    assert config.format == :webp
    assert config.difficulty == 3
  end

  test "options given to new/1 win over the application config" do
    Application.put_env(:rucaptcha, :length, 7)

    assert Config.new(length: 3).length == 3
  end

  test "ignores application config that is not an option" do
    Application.put_env(:rucaptcha, :nif_mode, :debug)

    assert %Config{length: 5} = Config.new()
  end
end
