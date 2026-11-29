/**
 * Piattaforma su cui gira l'app. Su iPhone/iPad (branch ios) cambiano interfaccia e alcune funzioni:
 * niente aggiornamenti dall'app, niente scelta della cartella, download con un comando nativo.
 * `?ios` nell'indirizzo forza l'aspetto iOS durante lo sviluppo nel browser.
 */
const ua = typeof navigator !== "undefined" ? navigator.userAgent : "";

export const isIOS =
  /iPhone|iPad|iPod/.test(ua) ||
  (/Macintosh/.test(ua) && typeof navigator !== "undefined" && navigator.maxTouchPoints > 1) ||
  (typeof location !== "undefined" && new URLSearchParams(location.search).has("ios"));

/** Funzioni che esistono solo su computer. */
export const isDesktop = !isIOS;

if (typeof document !== "undefined" && isIOS) document.documentElement.classList.add("ios");
