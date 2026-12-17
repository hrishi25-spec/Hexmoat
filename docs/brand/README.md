# Hexmoat brand assets

**Hexmoat** · *Hold the perimeter.*

Open-source cybersecurity intelligence and security posture management platform. The identity is **The Keep** (Design 3, originally created by Grok): an outer hexagonal curtain, an empty courtyard and an east-facing copper gate. Preserve the geometry, proportions and gate colour.

**Created with Grok.** See the [brand and trademark policy](../../TRADEMARKS.md) and [NOTICE](../../NOTICE) for permitted identity usage, artwork provenance and third-party rights. On 17 December 2026, the project owner confirmed permission to use the artwork for Hexmoat. This records the owner's confirmation, not independent legal clearance; applicable provider terms and attribution requirements continue to apply.

## Contents

| Path | What it is |
| --- | --- |
| [`BRAND_GUIDELINES.md`](BRAND_GUIDELINES.md) | Official brand guidelines v1.0 |
| [`tokens.json`](tokens.json), [`design-tokens/`](design-tokens/) | Official colour, typography, spacing and contrast tokens |
| [`logos/`](logos/) | Final symbol, primary, stacked and wordmark files. `*-light` is for light surfaces, `*-dark` for dark surfaces; `mono-*` variants omit the gate fill |
| [`icons/`](icons/) | Original square favicon, multi-resolution ICO, app tile, Apple touch icon and avatar |
| [`banners/`](banners/) | Outlined GitHub README, social preview and Open Graph graphics as SVG and PNG |
| [`source/live-text/`](source/live-text/) | Editable kit sources that still contain live `<text>`. **Not final artwork** — never ship these |
| [`scripts/export_text_assets.py`](scripts/export_text_assets.py) | The kit's guarded text-to-path and PNG exporter |
| [`fonts/`](fonts/) | Verbatim OFL licence notices for the three approved families. No font binaries are redistributed here |

## Typography

| Role | Family | Licence | Upstream |
| --- | --- | --- | --- |
| Display, wordmark, headings | Space Grotesk | SIL OFL 1.1 | <https://github.com/floriankarsten/space-grotesk> |
| Body, interface | Plus Jakarta Sans | SIL OFL 1.1 | <https://github.com/tokotype/PlusJakartaSans> |
| Technical data, identifiers, code | JetBrains Mono | SIL OFL 1.1 | <https://github.com/JetBrains/JetBrainsMono> |

The web app installs the fonts from pinned `@fontsource-variable` packages (5.3.1) and Vite bundles the WOFF2 files same-origin. There is no Google Fonts or other runtime font request. The licence texts in [`fonts/`](fonts/) are copied from the upstream repositories or the pinned package, and `npm run build` copies them into `dist/licenses/fonts/` so independently distributed frontend bundles keep the required OFL notices.

## Regenerating the outlined lockups and banners

Requirements: Python 3, Inkscape, Fontconfig (`fc-match`) and the exact three font families installed for the current user. The exporter refuses to run when a family is missing; it never falls back silently.

```sh
work=$(mktemp -d)
cp -r docs/brand/source/live-text/logos docs/brand/source/live-text/banners "$work/"
mkdir -p "$work/scripts"
cp docs/brand/scripts/export_text_assets.py "$work/scripts/"
cd "$work" && python3 scripts/export_text_assets.py
```

If Inkscape is only available as an AppImage, extract it (`--appimage-extract`) and put a symlink named `inkscape` to its `AppRun` on `PATH`. The script writes `production/logos/` and `production/banners/`.

Before copying anything back, verify:

- No `<text>` element remains in any exported SVG.
- Every mark-bearing file still contains the exact Keep path from [`tokens.json`](tokens.json).
- The rendered glyphs are Space Grotesk / Plus Jakarta Sans / JetBrains Mono, not a fallback.
- Light and dark variants are legible on their intended grounds.

The committed files under `logos/` and `banners/` are the verified outputs. `symbol-*` and `icons/*` are font-independent originals from the kit and need no export.

## Using the identity in the app

- The shell renders the Keep inline in [`web/src/components/ui.tsx`](../../web/src/components/ui.tsx), using the official path and gate rectangle. The mark inherits Ink on light and Parchment on dark; the gate stays Copper `#C4622D`.
- Palette, theme and typography mappings live in [`web/src/index.css`](../../web/src/index.css).
- Favicon, ICO and Apple touch icon are served from [`web/public/`](../../web/public/).
- Use explicit text labels alongside severity colour. Keep the existing security severity mappings until an accessibility-tested change is approved.
- `foreign` (`#2F6FED`) is a misuse specimen only. Never use it in product or marketing.

## Provenance

The assets came from the owner-supplied **Hexmoat Brand Kit v1.0**. Its `SHA256SUMS.txt` was verified before import. Text-bearing kit sources were outlined with Inkscape 1.4.4 and the exact approved fonts; the geometry was not redrawn. Do not rotate, reflect, distort, recolour, outline, shadow or place the mark over busy imagery.

[`SHA256SUMS.txt`](SHA256SUMS.txt) records the committed brand files, including this documentation. Verify with `cd docs/brand && sha256sum -c SHA256SUMS.txt`.
