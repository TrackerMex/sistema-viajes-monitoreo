// Lectura de web/src/styles/tokens.css (sistema-de-diseno). Las pruebas
// comparan el archivo con docs/visual-direction.md.

export interface BloqueCss {
  /** Lo que va antes de la llave: `@theme`, `@theme inline`, `:root`, `@media (…)`. */
  cabecera: string;
  /** Declaraciones directas del bloque, en orden: [propiedad, valor]. */
  declaraciones: [string, string][];
  /** Bloques anidados. */
  hijos: BloqueCss[];
}

function sinComentarios(css: string): string {
  return css.replace(/\/\*[\s\S]*?\*\//g, "");
}

interface Contenido {
  declaraciones: [string, string][];
  hijos: BloqueCss[];
  /** Posición de la llave que cierra el bloque (o el final del texto). */
  fin: number;
}

function leerContenido(css: string, desde: number): Contenido {
  const hijos: BloqueCss[] = [];
  const declaraciones: [string, string][] = [];
  let texto = "";
  let i = desde;
  while (i < css.length) {
    const c = css[i];
    if (c === "{") {
      const interior = leerContenido(css, i + 1);
      hijos.push({
        cabecera: texto.trim(),
        declaraciones: interior.declaraciones,
        hijos: interior.hijos,
      });
      texto = "";
      i = interior.fin + 1;
      continue;
    }
    if (c === "}") break;
    if (c === ";") {
      const dos = texto.indexOf(":");
      if (dos > 0) {
        declaraciones.push([texto.slice(0, dos).trim(), texto.slice(dos + 1).trim()]);
      }
      texto = "";
    } else {
      texto += c;
    }
    i++;
  }
  return { declaraciones, hijos, fin: i };
}

/** Los bloques de primer nivel de una hoja de estilos, con sus anidados. */
export function bloquesDeCss(css: string): BloqueCss[] {
  return leerContenido(sinComentarios(css), 0).hijos;
}

const RAICES = ["@theme", "@theme inline", ":root"];

/**
 * Las variables de `@theme`, `@theme inline` y `:root` de primer nivel (sin
 * las reasignaciones de celular): nombre → valor tal como está escrito.
 */
export function leerTokens(css: string): Record<string, string> {
  const tokens: Record<string, string> = {};
  for (const bloque of bloquesDeCss(css)) {
    if (!RAICES.includes(bloque.cabecera)) continue;
    for (const [nombre, valor] of bloque.declaraciones) {
      if (nombre.startsWith("--") && !nombre.endsWith("*")) tokens[nombre] = valor;
    }
  }
  return tokens;
}
