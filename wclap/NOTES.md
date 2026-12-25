# Polarity SC Dark

A WCLAP port of [Polarity-SC-Dark](https://github.com/polarity/plugin.nih.polarity-sc-dark) by Robert Polarity Agthe, which is made from
Spectral Compressor by Robbert van der Helm (GPL-3.0-or-later). It is not an official build. The original has no tags: this is commit
cc990a1, version 0.5.4 as in `plugin/Cargo.toml`.

Build: `scripts/build-port.sh ../polarity-sc-dark` in `circuit-forge`. It fetches Rust 1.94.1 by itself. The versions of the crates are those of
the original's `Cargo.lock`.

## What works

Tried by script in the kit's test page, in Chromium, WebKit and Firefox: sliders by dragging, wheel, typing a value and double click, the
three modes, Delta, Bypass, Match, curve matching, Clear, Freeze, the export of the IR (a download), the link in the title. In Chromium also
saving, replacing and choosing curve presets, which are still in the menu after the editor was reopened,
and changing the display's scale while the editor is open. With the audio never started and with it
stopped: dragging, Bypass, Delta, presets, loading a state, reopening the editor. The editor looks like the original's picture,
`Polarity-SC-Dark.png`, and the same in all three browsers.

The sound was compared with the original, built natively from the same commit, in 36 cases: the three modes at 44.1, 48 and 96 kHz, blocks of
64 to 1024 samples, FFT windows of 64 to 32768, with sidechain, Freeze and automation. A native build of this branch is identical to the bit.
`module.wasm` is at most -135 dB apart from it, because the FFT uses other SIMD instructions and WebAssembly has no flush to zero. States are the same
and load in each other.

## What doesn't

- **Presets are kept by the host's plugin folder, not by the browser.** Without one, they last as long as the plugin does.
- "Export IR" downloads `polarity-sc-dark-freeze-ir.wav` instead of asking for a place.
- "Save" for a curve preset asks for a name in the editor. Names that a file can't have are refused, a taken one has to be confirmed.
- Names of curve presets in Japanese or with emoji work, but the menu shows boxes for them: the editor only has Noto Sans.

`process` doesn't allocate: counted in the module with the editor open, in the three modes, with moving parameters, changes of the FFT window, Freeze and
both matches.

Not tested: the page in a native host, touch, pasting in Firefox.

## What was changed

- `plugin/src/lib.rs`: in the module `wclap/src/module.rs` takes the place of the editor. No VST3 for WebAssembly.
- `editor.rs`, `match_button.rs`, `match_curve_button.rs`: waiting for a result is one function, `poll()`. In a page it looks once per picture
  instead of sleeping in a thread. Freeze's IR arrives there later than the parameter, so the editor looks again when it does.
- `editor.rs`, `export_ir_button.rs`, `curve_preset.rs`: a name dialog, a download and a folder in memory in place of the desktop's.
- `match_curve.rs`: the fit at the end of curve matching allocated on the audio thread, in the original too. It uses a buffer made beforehand, the results are
  identical to the bit (2873 random spectra).
- `lib.rs`: the FFT plan goes by the window size that the buffers have. The parameter was read twice in a block, and a state loaded in between, which the
  original allows too, ended the plugin.
- `lib.rs`: infinite and NaN samples count as silence, also when an extreme gain makes them. One of them ended the original with compression on, and
  changed its level for good without. Sound without them is the same to the bit.
- New are this folder, `.github/workflows/wclap.yml` and a line in the README. The original's workflow, which would run on every push, and
  its texts are gone.

Native builds differ from the original in `match_curve.rs` and `lib.rs`. NIH-plug, VIZIA, baseview and femtovg are patched by the kit when it builds, not here.
