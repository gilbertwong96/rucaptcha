defmodule RucaptchaTest do
  use ExUnit.Case, async: true

  @png_signature <<0x89, "PNG\r\n", 0x1A, "\n">>
  @jpeg_signature <<0xFF, 0xD8, 0xFF>>

  describe "generate/0" do
    test "returns a captcha with a default length text and a png image" do
      captcha = Rucaptcha.generate()

      assert %Rucaptcha{} = captcha
      assert String.length(captcha.text) == 5
      assert captcha.format == :png
      assert <<@png_signature, _::binary>> = captcha.image
    end

    test "draws the image at 220x70" do
      captcha = Rucaptcha.generate()

      assert <<@png_signature, _length::32, "IHDR", width::32, height::32, _::binary>> =
               captcha.image

      assert width == 220
      assert height == 70
    end

    test "only uses characters that are readable" do
      captcha = Rucaptcha.generate()

      assert captcha.text =~ ~r/\A[2-9a-hj-km-np-z]+\z/
    end

    test "lowercases the text when case_sensitive is false" do
      texts = for _ <- 1..20, do: Rucaptcha.generate().text

      assert Enum.any?(texts, &uppercase?/1) == false
    end

    test "keeps the original case when case_sensitive is true" do
      texts = for _ <- 1..20, do: Rucaptcha.generate(case_sensitive: true).text

      assert Enum.any?(texts, &uppercase?/1)
    end

    test "generates a different text on every call" do
      texts = for _ <- 1..10, do: Rucaptcha.generate().text

      assert texts |> Enum.uniq() |> length() == 10
    end
  end

  describe "generate/1" do
    test "honours the length option" do
      assert String.length(Rucaptcha.generate(length: 3).text) == 3
      assert String.length(Rucaptcha.generate(length: 7).text) == 7
    end

    test "encodes the image in the requested format" do
      assert <<@png_signature, _::binary>> = Rucaptcha.generate(format: :png).image
      assert <<@jpeg_signature, _::binary>> = Rucaptcha.generate(format: :jpeg).image
      assert <<"RIFF", _size::32, "WEBP", _::binary>> = Rucaptcha.generate(format: :webp).image
    end

    test "accepts the format as a string" do
      assert %Rucaptcha{format: :webp} = Rucaptcha.generate(format: "webp")
    end

    test "renders every size preset" do
      presets = [
        default: {220, 70},
        narrow: {200, 70},
        compact: {200, 50},
        small: {150, 50},
        large: {300, 100}
      ]

      for {size, {width, height}} <- presets do
        captcha = Rucaptcha.generate(size: size)

        assert <<@png_signature, _length::32, "IHDR", w::32, h::32, _::binary>> = captcha.image
        assert {w, h} == {width, height}, "#{size} rendered as #{w}x#{h}"
        assert String.length(captcha.text) == 5
      end
    end

    test "renders a custom width and height" do
      for {size, {width, height}} <- [{{180, 60}, {180, 60}}, {{260, 80}, {260, 80}}] do
        captcha = Rucaptcha.generate(size: size)

        assert <<@png_signature, _length::32, "IHDR", w::32, h::32, _::binary>> = captcha.image
        assert {w, h} == {width, height}
      end
    end

    test "renders without interference when everything is switched off" do
      captcha = Rucaptcha.generate(line: false, noise: false, circle: false, length: 4)

      assert String.length(captcha.text) == 4
      assert <<@png_signature, _::binary>> = captcha.image
    end
  end

  describe "content_type/1" do
    test "maps the format to a mime type" do
      assert Rucaptcha.content_type(Rucaptcha.generate(format: :png)) == "image/png"
      assert Rucaptcha.content_type(Rucaptcha.generate(format: :jpeg)) == "image/jpeg"
      assert Rucaptcha.content_type(Rucaptcha.generate(format: :webp)) == "image/webp"
    end
  end

  defp uppercase?(text), do: text != String.downcase(text)
end
