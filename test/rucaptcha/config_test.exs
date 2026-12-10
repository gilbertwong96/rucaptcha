defmodule Rucaptcha.ConfigTest do
  use ExUnit.Case, async: true

  alias Rucaptcha.Config

  describe "new/1" do
    test "fills in the defaults" do
      assert %Config{
               length: 5,
               difficulty: 3,
               line: true,
               noise: false,
               circle: true,
               format: :png,
               case_sensitive: false
             } = Config.new()
    end

    test "overrides defaults with the given options" do
      config = Config.new(length: 7, difficulty: 9, line: false, format: :webp)

      assert config.length == 7
      assert config.difficulty == 9
      assert config.line == false
      assert config.format == :webp
    end

    test "accepts a map" do
      assert %Config{length: 3} = Config.new(%{length: 3})
    end

    test "accepts string keys" do
      assert %Config{length: 3, format: :jpeg} = Config.new(%{"length" => 3, "format" => "jpeg"})
    end

    test "rejects unknown options" do
      assert_raise ArgumentError, fn -> Config.new(lenght: 3) end
    end

    test "rejects a length outside 3..7" do
      assert_raise ArgumentError, ~r/length/, fn -> Config.new(length: 2) end
      assert_raise ArgumentError, ~r/length/, fn -> Config.new(length: 8) end
    end

    test "rejects a difficulty outside 1..10" do
      assert_raise ArgumentError, ~r/difficulty/, fn -> Config.new(difficulty: 0) end
      assert_raise ArgumentError, ~r/difficulty/, fn -> Config.new(difficulty: 11) end
    end

    test "rejects an unsupported format" do
      assert_raise ArgumentError, ~r/format/, fn -> Config.new(format: :gif) end
    end

    test "resolves the size preset into width and height" do
      assert %Config{width: 220, height: 70} = Config.new()
      assert %Config{width: 200, height: 70} = Config.new(size: :narrow)
      assert %Config{width: 200, height: 50} = Config.new(size: :compact)
      assert %Config{width: 150, height: 50} = Config.new(size: :small)
      assert %Config{width: 300, height: 100} = Config.new(size: :large)
    end

    test "accepts the size as a string" do
      assert %Config{width: 300, height: 100, size: :large} = Config.new(size: "large")
    end

    test "accepts a width and height tuple" do
      assert %Config{size: {200, 60}, width: 200, height: 60} = Config.new(size: {200, 60})
    end

    test "accepts the tuple bounds" do
      assert %Config{width: 64, height: 32} = Config.new(size: {64, 32})
      assert %Config{width: 1024, height: 512} = Config.new(size: {1024, 512})
    end

    test "rejects a tuple outside the bounds" do
      assert_raise ArgumentError, ~r/width/, fn -> Config.new(size: {63, 70}) end
      assert_raise ArgumentError, ~r/width/, fn -> Config.new(size: {1025, 70}) end
      assert_raise ArgumentError, ~r/height/, fn -> Config.new(size: {200, 31}) end
      assert_raise ArgumentError, ~r/height/, fn -> Config.new(size: {200, 513}) end
    end

    test "rejects malformed sizes" do
      assert_raise ArgumentError, ~r/size/, fn -> Config.new(size: {200}) end
      assert_raise ArgumentError, ~r/size/, fn -> Config.new(size: {200, "60"}) end
      assert_raise ArgumentError, ~r/size/, fn -> Config.new(size: "200x60") end
    end

    test "rejects an unknown size preset" do
      assert_raise ArgumentError, ~r/size/, fn -> Config.new(size: :huge) end
    end

    test "rejects non boolean switches" do
      assert_raise ArgumentError, ~r/line/, fn -> Config.new(line: "yes") end
    end
  end
end
