# Changelog

## Unreleased

## 0.1.0 - 2026-12-11

### Added

- `Rucaptcha.generate/1` renders a captcha and returns `%Rucaptcha.Captcha{}` with the text, the
  encoded image and its format. `Rucaptcha.content_type/1` gives the matching MIME type.
- Options can be passed per call or set globally under the `:rucaptcha` app: `:length`,
  `:difficulty`, `:line`, `:noise`, `:circle`, `:format` (`:png`, `:jpeg`, `:webp`),
  `:case_sensitive` and `:size`. Values outside the documented ranges raise `ArgumentError`.
- Five size presets — `:default` (220x70), `:narrow`, `:compact`, `:small`, `:large` — plus a
  `{width, height}` tuple for anything between 64x32 and 1024x512.
- Precompiled NIFs for macOS on Apple silicon, Linux on arm64 and x86-64 (glibc 2.28 or newer) and
  Windows on x86-64, so installing needs no Rust toolchain. Set `RUCAPTCHA_BUILD=true` with
  `rustler` in your own dependencies to build from source instead.

### Notes

- The image is drawn by a Rust NIF; there is no external service, no image library and no font
  files to install.
