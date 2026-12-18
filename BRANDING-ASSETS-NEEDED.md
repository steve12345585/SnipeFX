# SnipeFX — branding assets needed / pending

Status of the rebrand asset pass. Mirrors `SnipeVector/BRANDING-ASSETS-NEEDED.md`.

## Done (this pass)

- `assets/app-icon/` — regenerated from `logo-assets-export/Craft/SNIPEfx-icon.png`
  (metallic "FX" monogram + scope emblem): `snipefx.svg`, `snipefx-small.svg`,
  `snipefx-1024.png`, `snipefx-macos-512.png`, `hicolor/` 16→512, `.ico`, `.icns`.
- `docs/brand/` — `snipefx-wordmark.png` (from `SNIPESfx-WORD.png`),
  `snipefx-icon.png`, `LICENSE-brand.txt` (Snipe Group Limited terms).
  The 8 upstream `artcraft-*` marks were removed (recoverable via git history).
- `NOTICE`, `ATTRIBUTION.md`, `assets/app-icon/{LICENSE.txt,README.md}` rewritten for
  the new art + Snipe marks.
- Dual file format: `.snipefx` written, `.ecproj`/`.ecprojx` still opens (the project
  extension is an app-side literal — open/import dialogs, autosave, render queue and
  `Info.plist` updated; no format-crate const change needed).
- EffectCraft-era profile/settings compat: `platform_dir` falls back to an existing
  `EffectCraft` folder, `EFFECTCRAFT_CONFIG_DIR` env alias, `EffectCraft.portable` marker
  and `EffectCraftData` portable dir.

## Pending — asset multipass (needs a built app)

- `assets/app-icon/snipefx-nightly-*` — still upstream nightly art (renamed only).
  Re-render from the new masters when a real nightly icon variant is designed.
- `docs/images/shot-*.png`, `art-*.png` — upstream screenshots; retake from a SnipeFX
  build.
- `snipefx.svg`/`snipefx-small.svg` embed the raster master (interim). A true vector
  trace replaces them when the SVG masters exist.
- Localized README art refs — same multipass.
- `plugins/examples/*/snipefx-plugin.json` — renames done; plugin SDK docs may
  reference the old names in prose not covered by the sweep exclusions.
- `i18n` — `crates/ui-egui/locales/*.toml` swept; Snipe-i18n shipped filenames still
  follow upstream names (embedded by name, works; future rename pass).

## Deliberately kept upstream (provenance)

- `NOTICE`/`ATTRIBUTION.md`/`LICENSE-MIT` ArtCraft contributor copyright lines.
- `docs/` prose that cites upstream issue numbers and the EffectCraft heritage.
- `.fig` (Figma) import strings and `craft_effectcraft_format` crate names.
