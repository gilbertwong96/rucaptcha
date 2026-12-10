defmodule Rucaptcha do
  @moduledoc """
  Captcha image generator, drawn by a Rust NIF.

  A port of [rucaptcha](https://github.com/huacnlee/rucaptcha) that drops the
  Rails glue: this library only renders the image and hands back the text. Where
  the code is stored, how it expires and how it is verified is up to you.

      captcha = Rucaptcha.generate()
      captcha.text   #=> "k7m2x"
      captcha.image  #=> <<137, 80, 78, 71, ...>>

  See `Rucaptcha.Config` for the available options.
  """

  alias Rucaptcha.{Config, Native}

  @type t :: %__MODULE__{
          text: String.t(),
          image: binary(),
          format: Config.format()
        }

  defstruct [:text, :image, :format]

  @doc """
  Generates a captcha image and its text.

  Options are documented in `Rucaptcha.Config`; they override the `:rucaptcha`
  application config.

  Raises `ArgumentError` when an option is unknown or out of range.

  ## Examples

      captcha = Rucaptcha.generate(length: 5, format: :png)
      #=> %Rucaptcha{text: "k7m2x", image: <<137, 80, 78, 71, ...>>, format: :png}

  """
  @spec generate(keyword() | map()) :: t()
  def generate(opts \\ []) do
    config = Config.new(opts)

    {text, image} =
      Native.create(
        config.length,
        config.difficulty,
        config.line,
        config.noise,
        config.circle,
        Atom.to_string(config.format),
        config.width,
        config.height
      )

    %__MODULE__{
      text: if(config.case_sensitive, do: text, else: String.downcase(text)),
      image: image,
      format: config.format
    }
  end

  @doc """
  Returns the mime type of a captcha image.

  ## Examples

      Rucaptcha.content_type(Rucaptcha.generate(format: :jpeg))
      #=> "image/jpeg"

  """
  @spec content_type(t() | Config.format()) :: String.t()
  def content_type(%__MODULE__{format: format}), do: content_type(format)
  def content_type(:png), do: "image/png"
  def content_type(:jpeg), do: "image/jpeg"
  def content_type(:webp), do: "image/webp"
end
