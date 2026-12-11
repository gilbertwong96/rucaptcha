import Config

# This repository always builds the NIF from source, so a change under
# `native/` is what runs in tests. The Hex package does not ship this file, so
# consumers get the precompiled library instead.
config :rustler_precompiled, :force_build, rucaptcha: true
