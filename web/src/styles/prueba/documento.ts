// Solo pruebas (sistema-de-diseno): lee las tablas de docs/visual-direction.md,
// que son la fuente de los tokens. Las pruebas de tokens.css las comparan con
// el archivo, así que la tabla y el código no pueden quedar distintos.
import { readFileSync } from "node:fs";
import { join } from "node:path";

// Sin `new URL(…, import.meta.url)`: en happy-dom, URL es la de happy-dom.
export const RAIZ = join(import.meta.dirname, "../../../../");
export const WEB = join(import.meta.dirname, "../../../");

export function leer(rutaDesdeLaRaiz: string): string {
  return readFileSync(RAIZ + rutaDesdeLaRaiz, "utf8");
}

export const visualDirection = () => leer("docs/visual-direction.md");
export const tokensCss = () => leer("web/src/styles/tokens.css");
export const stylesCss = () => leer("web/src/styles.css");

export interface Tabla {
  encabezado: string[];
  filas: string[][];
}

function celdas(linea: string): string[] {
  return linea
    .trim()
    .replace(/^\|/, "")
    .replace(/\|$/, "")
    .split("|")
    .map((c) => c.trim());
}

/** Todas las tablas de un Markdown, también las sangradas dentro de una lista. */
export function tablasDeMarkdown(md: string): Tabla[] {
  const tablas: Tabla[] = [];
  const lineas = md.split("\n");
  for (let i = 0; i < lineas.length; i++) {
    const linea = lineas[i]?.trim() ?? "";
    const siguiente = lineas[i + 1]?.trim() ?? "";
    if (!linea.startsWith("|") || !/^\|[\s:|-]+\|$/.test(siguiente)) continue;
    const tabla: Tabla = { encabezado: celdas(linea), filas: [] };
    i += 2;
    while (i < lineas.length && (lineas[i]?.trim() ?? "").startsWith("|")) {
      tabla.filas.push(celdas(lineas[i] ?? ""));
      i++;
    }
    tablas.push(tabla);
  }
  return tablas;
}

/**
 * La tabla cuyo encabezado empieza con estas columnas y, si se da `prefijo`,
 * cuya primera celda empieza con ese código (`--radius-`). Falla si no hay
 * una sola.
 */
export function tablaCon(md: string, columnas: string[], prefijo = ""): Tabla {
  const halladas = tablasDeMarkdown(md).filter(
    (t) =>
      columnas.every((c, i) => t.encabezado[i] === c) &&
      (codigos(t.filas[0]?.[0] ?? "")[0] ?? "").startsWith(prefijo),
  );
  if (halladas.length !== 1) {
    throw new Error(
      `Se esperaba una tabla con «${columnas.join(" | ")}» y «${prefijo}»: ${halladas.length}`,
    );
  }
  return halladas[0] as Tabla;
}

/** Lo que va entre comillas invertidas en una celda: `--color-fondo` → --color-fondo. */
export function codigos(celda: string): string[] {
  return [...celda.matchAll(/`([^`]+)`/g)].map((m) => m[1] ?? "");
}

/** Pares nombre → valor de una tabla con «a / b» en las dos primeras columnas. */
export function pares(tabla: Tabla, columnaNombre = 0, columnaValor = 1): [string, string][] {
  const resultado: [string, string][] = [];
  for (const fila of tabla.filas) {
    const nombres = codigos(fila[columnaNombre] ?? "");
    const celdaValor = fila[columnaValor] ?? "";
    // Un valor sin comillas invertidas (`24px` escrito como 24px) vale tal cual.
    const valores = celdaValor.includes("`") ? codigos(celdaValor) : [celdaValor];
    if (nombres.length !== valores.length) {
      throw new Error(`Fila con ${nombres.length} nombres y ${valores.length} valores: ${fila}`);
    }
    nombres.forEach((nombre, i) => resultado.push([nombre, valores[i] ?? ""]));
  }
  return resultado;
}
