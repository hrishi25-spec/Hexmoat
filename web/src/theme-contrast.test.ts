import { describe, expect, it } from "vitest";
// The project intentionally has no @types/node; Vitest runs in Node, where
// node:fs is available. Reading the stylesheet from disk keeps this test
// independent of Vitest's CSS module stubbing.
// @ts-expect-error -- node:fs has no local type declarations.
import { readFileSync } from "node:fs";

const cwd = (globalThis as { process?: { cwd?: () => string } }).process?.cwd?.() ?? ".";
const css = readFileSync(`${cwd}/src/index.css`, "utf8");

/**
 * Regression guard for interactive accent contrast. Lighthouse audits one
 * rendered state at a time; this checks the token pairs used by the normal,
 * hover/active and focus states in both themes before they ever render.
 */
type Tokens = Record<string, string>;

function themeTokens(selector: string): Tokens {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const block = css.match(new RegExp(`${escaped}\\s*\\{([\\s\\S]*?)\\}`));
  if (!block) throw new Error(`Missing ${selector} block in index.css (got: ${css.slice(0, 120)})`);
  const tokens: Tokens = {};
  for (const [, name, value] of block[1].matchAll(/--([\w-]+)\s*:\s*([^;]+);/g)) {
    tokens[name] = value.trim();
  }
  return tokens;
}

function rgb(hex: string): [number, number, number] {
  const match = hex.match(/^#([0-9a-f]{6})$/i);
  if (!match) throw new Error(`Expected a six-digit hex colour, got ${hex}`);
  const value = match[1];
  return [0, 2, 4].map((offset) => parseInt(value.slice(offset, offset + 2), 16)) as [
    number,
    number,
    number,
  ];
}

function luminance(hex: string): number {
  const [r, g, b] = rgb(hex).map((channel) => {
    const value = channel / 255;
    return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(foreground: string, background: string): number {
  const [high, low] = [luminance(foreground), luminance(background)].sort((a, b) => b - a);
  return (high + 0.05) / (low + 0.05);
}

const themes = {
  light: themeTokens(":root"),
  dark: themeTokens(".dark"),
};

const textStates = [
  ["normal", "accent-contrast", "accent-solid"],
  ["hover", "accent-hover-contrast", "accent-solid-hover"],
  ["active", "accent-hover-contrast", "accent-solid-hover"],
] as const;

for (const [themeName, tokens] of Object.entries(themes)) {
  describe(`${themeName} theme accent states`, () => {
    for (const [state, foreground, background] of textStates) {
      it(`${state} text reaches 4.5:1`, () => {
        expect(contrast(tokens[foreground], tokens[background])).toBeGreaterThanOrEqual(4.5);
      });
    }

    it("focus ring reaches 3:1 against page and surface", () => {
      for (const ground of ["page", "surface"]) {
        expect(contrast(tokens["accent-text"], tokens[ground])).toBeGreaterThanOrEqual(3);
      }
    });
  });
}
