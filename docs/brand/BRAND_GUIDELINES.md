# Hexmoat — Brand guidelines v1.0

**The Keep · 17 December 2026**

Hexmoat is an open-source cybersecurity intelligence and security posture management platform. Hex is the machine; moat is the defensive boundary. The name in prose is **Hexmoat**. The wordmark is **HEXMOAT**.

**Tagline:** Hold the perimeter.

**Original short descriptor:** Open security intelligence for the ground you defend.

## Identity lock

- The Keep is the only approved logo concept. Preserve the original outer hexagonal curtain, empty inner courtyard, and east-facing copper gate. In monochrome omit the gate rectangle so the cut remains open, as in the original source.
- No rotation, reflection, distortion, added outlines, shadows, gradients, decorative shields, locks, or courtyard artwork. Do not recolour the gate or place the mark over busy imagery.
- Clear space: half the mark width on all sides outside the lockup. Minimum symbol size: 16 px. Minimum horizontal lockup width: 120 px (prefer the symbol below this).
- On Parchment use Ink + Copper; on Night use Parchment + Copper. For mono use Ink or Parchment with no gate fill. Do not add a new mark for individual modules.
- The only approved typography change is Space Grotesk replacing Syne and Plus Jakarta Sans replacing Source Sans 3; JetBrains Mono remains. The original open tracking and uppercase wordmark remain. The logo path and gate coordinates are copied from Grok's `marks.tsx`.

## Colour system

| Token | Hex | Role |
|---|---|---|
| night | `#121611` | Primary dark ground |
| keep | `#1C2420` | Dark panels |
| parchment | `#F3F0E7` | Primary light ground |
| bone | `#E6E1D4` | Light panels |
| ink | `#1A1F1A` | Primary text on light |
| stone | `#5C665E` | Muted text on light |
| mist | `#A7AFA4` | Muted text on dark |
| line | `#C8C0B0` | Light dividers |
| line-night | `#2C352F` | Dark dividers |
| copper | `#C4622D` | Brand gate/accent |
| copper-bright | `#E08A4A` | Copper text on dark |
| copper-deep | `#8C3E16` | Copper text on light |
| verdi | `#1F6F62` | Positive status on light |
| verdi-bright | `#3E9A88` | Positive status on dark |
| foreign | `#2F6FED` | Misuse example only; not a brand or UI colour |

`foreign` is preserved in the JSON and reference source solely as a misuse specimen; do not use it in production. Use Copper as a restrained brand accent, not normal-size body copy. Use deep copper on light grounds and bright copper on dark grounds. See `design-tokens/contrast.md`; do not use colour alone for severity or status. Preserve existing semantic security severity mappings until an accessibility-tested change is authorised.

## Typography

| Role | Family | Weights | Usage |
|---|---|---|---|
| Display | Space Grotesk | 600–700 | Wordmark (700), headlines, tagline |
| Body | Plus Jakarta Sans | 400–600 | UI, documentation, descriptions |
| Data | JetBrains Mono | 400–500 | CVE IDs, hashes, times, labels, terminal |

Brand tracking is 0.14em; the source horizontal SVG uses 5 user units at 42px. Do not letterspace body text. Keep the original layout and type hierarchy. The text-bearing SVGs deliberately retain live text until the exact fonts are installed and outlined. Do not distribute fallback-font renders as final logos.

## Applications

Use the original square Night favicon and rounded (22% corner radius) Night app tile. The GitHub avatar uses a square Night tile because hosts apply their own crop. Social and README graphics adapt the original repository specimen and OG lockup, with no new illustration or logo treatment. Use the short tagline without making guarantees of invulnerability.

## Voice

Calm, specific, precise. Name the issue and evidence. Avoid martial imagery, alarmist language, and unverifiable promises. Separate current features from planned ones.

## Brand rights and attribution

**Created with Grok.** The Keep concept originated in Grok-generated artwork, with subsequent typography adaptation and integration into Hexmoat. See the [brand and trademark policy](../../TRADEMARKS.md) and [NOTICE](../../NOTICE) for identity usage, provenance and third-party rights.

The project owner confirmed name availability and, on 17 December 2026, confirmed permission to use the Grok-generated artwork for Hexmoat. These are owner declarations; independent copyright and trademark conflict clearance has not been performed. Applicable provider terms and attribution requirements continue to apply. Project code uses Apache 2.0; do not infer trademark permissions, exclusive artwork ownership or changes to third-party licenses from this document. The brand kit does not redistribute font binaries; the application bundles fonts with their OFL notices.
