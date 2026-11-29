import {
  Hct,
  MaterialDynamicColors,
  SchemeTonalSpot,
  argbFromHex,
  hexFromArgb,
  sourceColorFromImageBytes,
  type DynamicColor,
} from "@material/material-color-utilities";
import { httpFetch } from "./net.ts";
import { isIOS } from "./platform.ts";

// Colori Material 3 come variabili CSS, ricavati da un colore di partenza: quello di myPodder o,
// con "Colori dalla copertina", quello della copertina in ascolto.

const BRAND = argbFromHex("#6750A4");

const roles: Record<string, DynamicColor> = {
  primary: MaterialDynamicColors.primary,
  "on-primary": MaterialDynamicColors.onPrimary,
  "primary-container": MaterialDynamicColors.primaryContainer,
  "on-primary-container": MaterialDynamicColors.onPrimaryContainer,
  secondary: MaterialDynamicColors.secondary,
  "on-secondary": MaterialDynamicColors.onSecondary,
  "secondary-container": MaterialDynamicColors.secondaryContainer,
  "on-secondary-container": MaterialDynamicColors.onSecondaryContainer,
  tertiary: MaterialDynamicColors.tertiary,
  "on-tertiary": MaterialDynamicColors.onTertiary,
  "tertiary-container": MaterialDynamicColors.tertiaryContainer,
  "on-tertiary-container": MaterialDynamicColors.onTertiaryContainer,
  error: MaterialDynamicColors.error,
  "on-error": MaterialDynamicColors.onError,
  "error-container": MaterialDynamicColors.errorContainer,
  "on-error-container": MaterialDynamicColors.onErrorContainer,
  surface: MaterialDynamicColors.surface,
  "on-surface": MaterialDynamicColors.onSurface,
  "surface-variant": MaterialDynamicColors.surfaceVariant,
  "on-surface-variant": MaterialDynamicColors.onSurfaceVariant,
  "surface-container-lowest": MaterialDynamicColors.surfaceContainerLowest,
  "surface-container-low": MaterialDynamicColors.surfaceContainerLow,
  "surface-container": MaterialDynamicColors.surfaceContainer,
  "surface-container-high": MaterialDynamicColors.surfaceContainerHigh,
  "surface-container-highest": MaterialDynamicColors.surfaceContainerHighest,
  outline: MaterialDynamicColors.outline,
  "outline-variant": MaterialDynamicColors.outlineVariant,
  "inverse-surface": MaterialDynamicColors.inverseSurface,
  "inverse-on-surface": MaterialDynamicColors.inverseOnSurface,
  "inverse-primary": MaterialDynamicColors.inversePrimary,
};

export function schemeCss(seed: number, dark: boolean): string {
  const scheme = new SchemeTonalSpot(Hct.fromInt(seed), dark, 0);
  return Object.entries(roles)
    .map(([name, role]) => `--md-${name}: ${hexFromArgb(role.getArgb(scheme))};`)
    .join(" ");
}

/**
 * Colori di sistema di iOS al posto dei ruoli Material (su iPhone): sfondi bianco/nero, testo
 * secondario grigio, separatori sottili e un solo colore d'accento.
 */
function iosCss(dark: boolean): string {
  const c = dark
    ? {
        tint: "#BF5AF2", tintSoft: "rgb(191 90 242 / 0.22)", bg: "#000000", grouped: "#000000", cell: "#1C1C1E",
        cell2: "#2C2C2E", cell3: "#3A3A3C", label: "#FFFFFF", label2: "#98989F", sep: "#38383A", fill: "rgb(118 118 128 / 0.24)",
        red: "#FF453A", green: "#30D158",
      }
    : {
        tint: "#AF52DE", tintSoft: "rgb(175 82 222 / 0.14)", bg: "#FFFFFF", grouped: "#F2F2F7", cell: "#FFFFFF",
        cell2: "#F2F2F7", cell3: "#E5E5EA", label: "#000000", label2: "#6C6C70", sep: "#C6C6C8", fill: "rgb(118 118 128 / 0.12)",
        red: "#FF3B30", green: "#34C759",
      };
  return [
    `--md-primary: ${c.tint}`, `--md-on-primary: #FFFFFF`,
    `--md-primary-container: ${c.tintSoft}`, `--md-on-primary-container: ${c.tint}`,
    `--md-secondary: ${c.tint}`, `--md-secondary-container: ${c.tintSoft}`, `--md-on-secondary-container: ${c.tint}`,
    `--md-tertiary-container: ${c.tint}`, `--md-on-tertiary-container: #FFFFFF`,
    `--md-surface: ${c.bg}`, `--md-on-surface: ${c.label}`, `--md-on-surface-variant: ${c.label2}`,
    `--md-surface-variant: ${c.cell2}`,
    `--md-surface-container-lowest: ${c.cell}`, `--md-surface-container-low: ${c.cell2}`, `--md-surface-container: ${c.cell2}`,
    `--md-surface-container-high: ${c.cell3}`, `--md-surface-container-highest: ${c.cell3}`,
    `--md-outline: ${c.sep}`, `--md-outline-variant: ${c.sep}`,
    `--md-error: ${c.red}`, `--md-on-error: #FFFFFF`,
    `--ios-grouped: ${c.grouped}`, `--ios-cell: ${c.cell}`, `--ios-fill: ${c.fill}`, `--ios-green: ${c.green}`,
    `--ios-bar: ${dark ? "rgb(22 22 24 / 0.82)" : "rgb(249 249 249 / 0.86)"}`,
  ].join("; ") + ";";
}

export function applyScheme(seed: number | null, dark: boolean) {
  const style = document.documentElement.style;
  style.cssText = schemeCss(seed ?? BRAND, dark) + (isIOS ? " " + iosCss(dark) : "");
  document.documentElement.dataset.theme = dark ? "dark" : "light";
}

const cache = new Map<string, number | null>();

/** Colore principale di una copertina (scaricata senza limiti CORS e ridotta per l'analisi). */
export async function coverSeed(url: string | null): Promise<number | null> {
  if (!url) return null;
  if (cache.has(url)) return cache.get(url)!;
  let seed: number | null = null;
  try {
    const r = await httpFetch(url);
    if (r.ok) {
      const bitmap = await createImageBitmap(await r.blob(), { resizeWidth: 96, resizeHeight: 96 });
      const canvas = new OffscreenCanvas(96, 96);
      const ctx = canvas.getContext("2d")!;
      ctx.drawImage(bitmap, 0, 0);
      seed = sourceColorFromImageBytes(ctx.getImageData(0, 0, 96, 96).data);
    }
  } catch {
    seed = null;
  }
  cache.set(url, seed);
  return seed;
}

/** true se il sistema usa il tema scuro (aggiornato quando cambia). */
export const systemDark = $state({ value: matchMedia("(prefers-color-scheme: dark)").matches });
matchMedia("(prefers-color-scheme: dark)").addEventListener("change", (e) => (systemDark.value = e.matches));
