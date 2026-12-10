defmodule Rucaptcha.Config do
  @moduledoc """
  Options accepted by `Rucaptcha.generate/1`.

  Every option has a default and can also be set globally:

      config :rucaptcha,
        length: 5,
        difficulty: 3

  Options given to `Rucaptcha.generate/1` win over the global ones.

  ## Options

    * `:length` - number of characters to draw, 3 to 7. Defaults to `5`.
    * `:difficulty` - how hard the image is to read, 1 to 10. Only affects the
      noise layer. Defaults to `3`.
    * `:line` - draw bezier interference lines. Defaults to `true`.
    * `:noise` - add gaussian noise, scaled by `:difficulty`. Defaults to `false`.
    * `:circle` - draw filled ellipses behind the characters. Defaults to `true`.
    * `:format` - `:png`, `:jpeg` or `:webp`, or the same as a string.
      Defaults to `:png`.
    * `:case_sensitive` - keep the generated text in its original case.
      When `false` the text is downcased. Defaults to `false`.
    * `:size` - one of the preset sizes below, or a `{width, height}` tuple.
      Defaults to `:default`.

  ## Sizes

  | Preset     | Pixels  |
  | ---------- | ------- |
  | `:default` | 220x70  |
  | `:narrow`  | 200x70  |
  | `:compact` | 200x50  |
  | `:small`   | 150x50  |
  | `:large`   | 300x100 |

  A tuple skips the presets and goes straight to the canvas:

      Rucaptcha.generate(size: {260, 80})

  Width must be `64..1024` and height `32..512`. The characters are scaled from
  the height, so a very wide and short canvas packs them together while a tall
  one stretches them.

  """

  @type format :: :png | :jpeg | :webp

  @type t :: %__MODULE__{
          length: 3..7,
          difficulty: 1..10,
          line: boolean(),
          noise: boolean(),
          circle: boolean(),
          format: format(),
          case_sensitive: boolean(),
          size: size(),
          width: pos_integer(),
          height: pos_integer()
        }

  @type size :: :default | :narrow | :compact | :small | :large | {pos_integer(), pos_integer()}

  defstruct length: 5,
            difficulty: 3,
            line: true,
            noise: false,
            circle: true,
            format: :png,
            case_sensitive: false,
            size: :default,
            width: 220,
            height: 70

  @sizes %{
    default: {220, 70},
    narrow: {200, 70},
    compact: {200, 50},
    small: {150, 50},
    large: {300, 100}
  }

  @min_width 64
  @max_width 1024
  @min_height 32
  @max_height 512

  @keys [:length, :difficulty, :line, :noise, :circle, :format, :case_sensitive, :size]
  @formats %{
    :png => :png,
    :jpeg => :jpeg,
    :jpg => :jpeg,
    :webp => :webp,
    "png" => :png,
    "jpeg" => :jpeg,
    "jpg" => :jpeg,
    "webp" => :webp
  }

  @doc """
  Builds a config from `:rucaptcha` application defaults and the given options.

  Raises `ArgumentError` when an option is unknown or out of range.
  """
  @spec new(keyword() | map()) :: t()
  def new(opts \\ []) do
    %__MODULE__{}
    |> Map.from_struct()
    |> Map.merge(global_opts())
    |> Map.merge(Map.new(options!(opts)))
    |> normalize_format()
    |> normalize_size()
    |> then(&struct!(__MODULE__, &1))
    |> validate!()
  end

  defp global_opts do
    :rucaptcha
    |> Application.get_all_env()
    |> Keyword.take(@keys)
    |> Map.new()
  end

  defp options!(opts) when is_list(opts) or is_map(opts) do
    Enum.map(opts, fn
      {key, value} when is_atom(key) or is_binary(key) -> {known_key!(key), value}
      other -> raise ArgumentError, "expected an option tuple, got: #{inspect(other)}"
    end)
  end

  defp options!(other) do
    raise ArgumentError, "expected a keyword list or a map, got: #{inspect(other)}"
  end

  defp known_key!(key) when is_binary(key) do
    case Enum.find(@keys, &(Atom.to_string(&1) == key)) do
      nil -> raise ArgumentError, "unknown option #{inspect(key)}"
      atom -> atom
    end
  end

  defp known_key!(key) when key in @keys, do: key
  defp known_key!(key), do: raise(ArgumentError, "unknown option #{inspect(key)}")

  defp normalize_format(%{format: format} = config) do
    case Map.fetch(@formats, format) do
      {:ok, normalized} -> %{config | format: normalized}
      :error -> config
    end
  end

  defp normalize_size(%{size: {width, height}} = config)
       when is_integer(width) and is_integer(height) do
    %{config | width: width, height: height}
  end

  defp normalize_size(%{size: size} = config) do
    case fetch_preset(size) do
      {preset, {width, height}} -> %{config | size: preset, width: width, height: height}
      nil -> config
    end
  end

  defp fetch_preset(size) when is_binary(size) do
    Enum.find(@sizes, fn {preset, _} -> Atom.to_string(preset) == size end)
  end

  defp fetch_preset(size) when is_atom(size) do
    case Map.fetch(@sizes, size) do
      {:ok, dimensions} -> {size, dimensions}
      :error -> nil
    end
  end

  defp fetch_preset(_size), do: nil

  defp validate_size!({width, height}) when is_integer(width) and is_integer(height) do
    validate_dimension!(:width, width, @min_width, @max_width)
    validate_dimension!(:height, height, @min_height, @max_height)
  end

  defp validate_size!(size) when is_atom(size) do
    unless Map.has_key?(@sizes, size) do
      presets = @sizes |> Map.keys() |> Enum.sort() |> Enum.map_join(", ", &inspect/1)

      raise ArgumentError,
            "size must be one of #{presets} or a {width, height} tuple, got: #{inspect(size)}"
    end
  end

  defp validate_size!(size) do
    presets = @sizes |> Map.keys() |> Enum.sort() |> Enum.map_join(", ", &inspect/1)

    raise ArgumentError,
          "size must be one of #{presets} or a {width, height} tuple, got: #{inspect(size)}"
  end

  defp validate_dimension!(name, value, min, max) do
    unless value in min..max do
      raise ArgumentError,
            "size #{name} must be between #{min} and #{max}, got: #{inspect(value)}"
    end
  end

  defp validate!(config) do
    unless config.length in 3..7 do
      raise ArgumentError,
            "length must be between 3 and 7, got: #{inspect(config.length)}"
    end

    unless config.difficulty in 1..10 do
      raise ArgumentError,
            "difficulty must be between 1 and 10, got: #{inspect(config.difficulty)}"
    end

    validate_size!(config.size)

    unless config.format in [:png, :jpeg, :webp] do
      raise ArgumentError,
            "format must be one of :png, :jpeg or :webp, got: #{inspect(config.format)}"
    end

    for key <- [:line, :noise, :circle, :case_sensitive] do
      unless is_boolean(Map.fetch!(config, key)) do
        raise ArgumentError,
              "#{key} must be a boolean, got: #{inspect(Map.fetch!(config, key))}"
      end
    end

    config
  end
end
