// migracion-convivencia-lectura, R10: lee el nonce de CSP que el servidor
// inyecta en <meta property="csp-nonce"> para pasarlo a Clerk y Base UI.

/** Marcador que Vite deja en el build y el servidor sustituye en cada respuesta. */
export const MARCADOR_NONCE = "__TRACKER_CSP_NONCE__";

/**
 * Lee el nonce actual desde `<meta property="csp-nonce">`.
 * Usa la propiedad `.nonce` porque el navegador oculta el atributo cuando aplica CSP;
 * mantiene lectura de atributo como respaldo para entornos de prueba sin reflejo DOM.
 */
export function leerNonce(): string | undefined {
  if (typeof document === "undefined") return undefined;
  const meta = document.querySelector<HTMLElement>('meta[property="csp-nonce"]');
  const nonce = meta?.nonce || meta?.getAttribute("nonce") || "";
  return nonce || undefined;
}
