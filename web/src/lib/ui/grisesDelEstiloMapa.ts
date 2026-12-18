// Conversión a grises de los colores del estilo de OpenFreeMap (mapa-en-vivo,
// 4e/2): módulo puro que siempre devuelve hexadecimal calculado. La vista en
// grises sale de los tokens del proyecto; el estilo base se pinta sin color.

function aGrisRgb(r: number, g: number, b: number): number {
  return Math.max(0, Math.min(255, Math.round(0.2126 * r + 0.7152 * g + 0.0722 * b)));
}

function hexDe(luminancia: number, alfaHex: string | undefined): string {
  const l = luminancia.toString(16).padStart(2, "0");
  return `#${l}${l}${l}${alfaHex ?? ""}`;
}

function alfaAHex(alfa: string | undefined): string | undefined {
  if (alfa === undefined) return undefined;
  const valor = Number(alfa);
  if (!Number.isFinite(valor) || valor >= 1) return undefined;
  if (valor <= 0) return "00";
  return Math.round(valor * 255)
    .toString(16)
    .padStart(2, "0");
}

/** Un color CSS (hex, rgb/rgba, hsl/hsla) a gris hexadecimal; si no es color, tal cual. */
export function valorAGris(valor: unknown): unknown {
  if (typeof valor !== "string") return valor;
  const limpio = valor.trim();

  const m3 = /^#([0-9a-f]{3})([0-9a-f])?$/i.exec(limpio);
  if (m3) {
    const [r, g, b] = Array.from(m3[1]!).map((c) => parseInt(c + c, 16));
    const alfa = m3[2] ? m3[2]! + m3[2]! : undefined;
    return hexDe(aGrisRgb(r!, g!, b!), alfa && alfa !== "ff" ? alfa : undefined);
  }
  const m6 = /^#([0-9a-f]{6})([0-9a-f]{2})?$/i.exec(limpio);
  if (m6) {
    const h = m6[1]!;
    const r = parseInt(h.slice(0, 2), 16);
    const g = parseInt(h.slice(2, 4), 16);
    const b = parseInt(h.slice(4, 6), 16);
    const alfa = m6[2] && m6[2] !== "ff" ? m6[2] : undefined;
    return hexDe(aGrisRgb(r, g, b), alfa);
  }

  const mRgb = /^rgba?\(\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)(?:\s*,\s*([\d.]+))?\s*\)$/i.exec(
    limpio,
  );
  if (mRgb) {
    const r = Number(mRgb[1]);
    const g = Number(mRgb[2]);
    const b = Number(mRgb[3]);
    return hexDe(aGrisRgb(r, g, b), alfaAHex(mRgb[4]));
  }

  const mHsl = /^hsla?\(\s*[\d.]+\s*,\s*([\d.]+)%\s*,\s*([\d.]+)%(?:\s*,\s*([\d.]+))?\s*\)$/i.exec(
    limpio,
  );
  if (mHsl) {
    const ligereza = Math.round((Number(mHsl[2]) / 100) * 255);
    return hexDe(Math.max(0, Math.min(255, ligereza)), alfaAHex(mHsl[3]));
  }

  return valor;
}

/** Recorre arreglos (p. ej. los `stops` de una capa) convirtiendo cada color. */
export function desaturarValor(valor: unknown): unknown {
  if (Array.isArray(valor)) {
    let cambio = false;
    const siguiente = valor.map((item) => {
      const convertido = desaturarValor(item);
      if (convertido !== item) cambio = true;
      return convertido;
    });
    return cambio ? siguiente : valor;
  }
  return valorAGris(valor);
}

const PROPIEDADES_POR_TIPO: Record<string, readonly string[]> = {
  background: ["background-color"],
  fill: ["fill-color", "fill-outline-color"],
  line: ["line-color"],
  symbol: ["text-color", "icon-color", "text-halo-color"],
};

/**
 * Para cada capa del estilo, las propiedades de pintura ya en gris
 * hexadecimal. Devuelve solo las que cambian, listas para `setPaintProperty`.
 */
export function grisesDeCapas(
  capas: readonly { id: string; type?: string | undefined }[],
  obtener: (capaId: string, propiedad: string) => unknown,
): { capaId: string; propiedad: string; valor: string }[] {
  const cambios: { capaId: string; propiedad: string; valor: string }[] = [];
  for (const capa of capas) {
    if (capa.id === "traza-real-capa" || capa.id === "tramo-programado-capa") continue;
    const propiedades = capa.type ? PROPIEDADES_POR_TIPO[capa.type] : undefined;
    if (!propiedades) continue;
    for (const propiedad of propiedades) {
      const actual = obtener(capa.id, propiedad);
      if (actual === undefined) continue;
      const gris = desaturarValor(actual);
      if (typeof gris === "string" && gris !== actual) {
        cambios.push({ capaId: capa.id, propiedad, valor: gris });
      }
    }
  }
  return cambios;
}
