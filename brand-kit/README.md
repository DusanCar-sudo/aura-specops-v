# ZeroFrame / Ren — social asset kit

A draft visual direction combining ZeroFrame's existing Z mark with Ren and Kairo artwork from the Ghost Relay project. Ren's backpack retains the Ghost Relay emblem; it is not the ZeroFrame logo. This is an intentional crossover, not an assertion that either product includes the other.

## Ready to use

- `exports/social-square.png` — 1080 × 1080 social post.
- `exports/video-title-16x9.png` — 1920 × 1080 opening card or thumbnail.
- `exports/vertical-endcard-9x16.png` — 1080 × 1920 vertical end card. Platform UI varies: preview before publishing and adjust text away from overlays.
- `exports/lower-third-16x9.png` — 1920 × 1080 transparent overlay for footage, with its editable source in `templates/`.
- `icons/avatar-ren-{1024,512,256}.png` — circular profile artwork. `icons/zeroframe-mark-{1024,512,256}.png` — app mark. `icons/ren-scarf.png` — transparent figure with the flying scarf.
- `icons/*.svg` and `templates/*.svg` — editable vectors. SVGs embed their raster imagery, so they can be moved without broken links; the Ren character itself is a raster layer, not a vector trace. `source/runner.svg` is the original editable vector source for Ren. Text remains text and may reflow if fonts are missing.

## Editing and export

Open an SVG in Inkscape or another SVG editor; ungroup to access text, ribbons, and imagery. Edit a *copy*: running `python build.py` regenerates and overwrites the supplied SVG and PNG files. To export an edited SVG with librsvg, for example:

```sh
rsvg-convert -o my-post.png my-post.svg
```

The type uses Roboto Condensed for headlines and JetBrains Mono for labels (with fallbacks); install those fonts to match the supplied PNGs. Long replacement text may overflow: manually adjust text size or line breaks. For a clip, put the title card at the head or end of a timeline, or place the transparent lower-third above footage. These are static assets, not animated clips. Keep the Z mark readable at small sizes; use the Z-only icon when the detailed avatar is too small.

## Palette and visual rules

- Ink `#070b10`, red `#ff3545`, paper `#f6f2ef`, cool-grey `#e5e7e8`.
- Treat Ren and the flying scarf as character artwork. Keep the figure recognisable, do not imply that the Ghost Relay backpack emblem is ZeroFrame's mark, and prefer the real Z mark for identification.
- One bold headline, brief mono metadata, and dark overlays for text contrast. Copy describes the workspace at a high level; verify any added feature or compatibility claims before publishing.

## Provenance and rights

- `source/runner.webp`, `source/runner.svg`, `source/sky.webp`: copied from `/home/dusan/from_home/ghost-relay/`. The flying scarf is reconstructed at a fixed instant from the original `src/scene.js` ribbon algorithm, in its original coordinates behind the original figure.
- `source/mark.svg`, `source/mark.png`: copied from `/home/dusan/aura-specops-v/assets/`.
- Project-supplied art; copyright and licensing terms were not established during this task. Confirm rights to reuse the Ghost Relay character, city artwork, and backpack emblem for ZeroFrame marketing before publication.
- No external stock artwork or AI generation was added. Social layouts and color treatment were created for this kit. Font files are not redistributed.
