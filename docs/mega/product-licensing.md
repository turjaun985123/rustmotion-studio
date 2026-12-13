# Licensing & attribution guidance (RM-1993; Plan 3 H11)

Not legal advice. This is the project's stated policy; when in
doubt, read the actual license text of the asset in question.

## The engine
MIT — see `LICENSE`. Use, modify, redistribute, sell products
made with it, keeping the copyright/license notice. Output you
render (frames, MP4s) is yours; the engine claims no rights over
your scenes, scripts, or videos.

## Bundled third-party material
- Fonts: bundled Noto fonts are OFL (SIL Open Font License);
  keep the OFL text with redistribution; do not sell the fonts
  alone; reserved font names respected.
- Example assets carry their own attribution — see each example's
  `assets/LICENSE.md` before reusing an asset outside the example.
- Dependencies: inventoried in the SBOM (Wave 6, 629 components
  at that gate); regenerate per release, do not cite stale counts
  as current.

## Templates
Built-in templates in `templates/` are MIT (manifest `license`
field), ship no asset files, and may be instantiated into
commercial projects freely. Your template's manifest license is
yours to state truthfully — it is not verified by the engine
(`docs/TEMPLATES.md`), which makes honesty the whole mechanism.
If your template bundles assets, each asset's license must permit
redistribution inside a template, and attribution files travel
with the template directory.

## Plugins
Plugins are separate works communicating through the plugin API;
their license is the author's choice, declared in plugin metadata
with capability scopes (`docs/PLUGINS.md`). A plugin that copies
engine source is bound by MIT terms for that source. Marketplace/
partner listings (future) must display license + compatibility
version before install (`product-community-governance.md`).

## Assets you bring
- glTF models, textures, audio, voice: you need rights for your
  use (including commercial/monetized video). "Downloaded it" is
  not a license. Keep a per-project `assets/LICENSE.md` habit:
  source, author, license, date obtained.
- Voice/music: placeholder tones in examples are not voice acting
  and not a music library; replace with material you hold rights to.
- AI-generated assets: follow the generating service's terms and
  your platform's disclosure rules; the engine cannot clear rights
  for you.

## Attribution template
```text
<Project> credits
Engine: RustMotion Studio (MIT)
Fonts: Noto Sans / Noto Sans Bengali (OFL 1.1)
Assets: <name> by <author>, <license>, <source URL>
Templates: <id> (MIT)
```

## Business-model boundary (H11)
Open-source engine (MIT) is the product. Any future hosted/
commercial offering must state its boundary here before launch:
what stays MIT forever, what is a service, and that existing MIT
releases cannot be retroactively relicensed.
