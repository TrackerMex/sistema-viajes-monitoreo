// Búsqueda de valores sueltos (sistema-de-diseno, R4): colores, fuentes,
// tamaños, pesos, radios, sombras y espaciados escritos fuera de tokens.css.
// La usa styles/valores-sueltos.test.ts, que la corre sobre web/src.
//
// Este archivo también se recorre: los nombres prohibidos van partidos con una
// clase de un solo carácter (r[o]unded, sh[a]dow) para no encontrarse a sí
// mismo.

export interface Contexto {
  /** Variables que define tokens.css (incluidos los alias de shadcn). */
  definidas: Set<string>;
  /** Espaciados con nombre de tokens.css (`riel`, `barra-inferior`). */
  espaciadosConNombre: string[];
}

interface Regla {
  motivo: string;
  patron: RegExp;
  /** Si devuelve false, la coincidencia se permite. */
  prohibe?: (coincidencia: RegExpMatchArray, contexto: Contexto) => boolean;
}

const INICIO = String.raw`(?<![\w-])`;
const FIN = String.raw`(?![\w-])`;
// Una clase no va seguida de «:» (eso sería una variante o la clave de un objeto).
const FIN_DE_CLASE = String.raw`(?![\w:-])`;
const UTILIDAD_DE_COLOR = String.raw`(?:bg|text|border-(?:x|y|t|r|b|l|s|e)|border|outline|ring-offset|ring|fill|stroke|divide|placeholder|caret|decoration|from|via|to|inset-sh[a]dow|drop-sh[a]dow|sh[a]dow|accent)`;
const PALETA = String.raw`(?:slate|gray|zinc|neutral|stone|red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose|white|black)`;
const ESPACIADO = String.raw`(?:(?:space|gap)-(?:x|y)|gap|px|py|pt|pr|pb|pl|ps|pe|p|mx|my|mt|mr|mb|ml|ms|me|m)`;
const ESCALA_DE_ESPACIADO = new Set(["0", "1", "2", "3", "4", "5", "6", "8"]);

const re = (fuente: string) => new RegExp(fuente, "g");

const REGLAS: Regla[] = [
  {
    motivo: "color literal",
    patron: re(String.raw`(?<![\w&])#(?:[0-9a-fA-F]{8}|[0-9a-fA-F]{6}|[0-9a-fA-F]{3,4})${FIN}`),
  },
  {
    motivo: "función de color",
    patron: re(
      String.raw`${INICIO}(?:r[g]ba?|h[s]la?|h[w]b|l[a]b|l[c]h|ok[l]ab|ok[l]ch|col[o]r-mix)\(`,
    ),
  },
  {
    motivo: "valor arbitrario de Tailwind",
    // Admite un nivel de corchetes adentro: has-[[aria-invalid=true]]:… es variante.
    patron: re(
      String.raw`(?<![\w[-])-?[a-z][a-z0-9-]*-\[(?:[^[\]\s]|\[[^\]\s]*\])*\](?!:|\/[\w-]+:)`,
    ),
  },
  {
    motivo: "propiedad arbitraria de Tailwind",
    patron: re(String.raw`${INICIO}\[(?:--)?[a-z][a-z-]*:[^\]\s]+\](?!:)`),
  },
  {
    motivo: "color de la paleta de Tailwind",
    patron: re(String.raw`${INICIO}${UTILIDAD_DE_COLOR}-${PALETA}(?:-\d{2,3})?${FIN_DE_CLASE}`),
  },
  {
    motivo: "opacidad sobre un color",
    patron: re(
      String.raw`${INICIO}${UTILIDAD_DE_COLOR}-[a-z][a-z0-9-]*\/(?:\d+|\[[^\]]+\]|\([^)]+\))`,
    ),
  },
  {
    motivo: "radio de la escala de Tailwind",
    patron: re(
      String.raw`${INICIO}r[o]unded(?:-(?:t|r|b|l|s|e|tl|tr|br|bl|ss|se|es|ee|x|y))?(?:-(?:xs|sm|md|lg|xl|2xl|3xl|4xl|full))?${FIN_DE_CLASE}`,
    ),
  },
  {
    motivo: "tamaño de texto de la escala de Tailwind",
    patron: re(String.raw`${INICIO}text-(?:xs|sm|base|lg|xl|[2-9]xl)(?:\/[\w.]+)?${FIN_DE_CLASE}`),
  },
  {
    motivo: "peso o familia de la escala de Tailwind",
    patron: re(
      String.raw`${INICIO}font-(?:thin|extralight|light|b[o]ld|extrab[o]ld|black|serif|mono)${FIN_DE_CLASE}`,
    ),
  },
  {
    motivo: "sombra de la escala de Tailwind",
    patron: re(
      String.raw`${INICIO}(?:sh[a]dow(?:-(?:2xs|xs|sm|md|lg|xl|2xl))?|(?:inset|drop|text)-sh[a]dow(?:-[\w]+)?)${FIN_DE_CLASE}`,
    ),
  },
  {
    motivo: "variante de modo oscuro",
    patron: re(String.raw`${INICIO}d[a]rk:`),
  },
  {
    motivo: "espaciado fuera de la escala",
    patron: re(String.raw`${INICIO}(-?)(${ESPACIADO})-([a-z0-9]+(?:[.-][a-z0-9]+)*)(?![\w.-])`),
    prohibe: ([, , utilidad = "", valor = ""], contexto) =>
      !ESCALA_DE_ESPACIADO.has(valor) &&
      !(valor === "auto" && utilidad.startsWith("m")) &&
      !contexto.espaciadosConNombre.includes(valor),
  },
  {
    motivo: "variable que tokens.css no define",
    patron: re(String.raw`var\(\s*(--(?:color|font|text|radius|sh[a]dow)-[\w-]+)\s*[,)]`),
    prohibe: ([, nombre = ""], contexto) => !contexto.definidas.has(nombre),
  },
  {
    motivo: "estilo en línea con un valor visual",
    patron: re(
      String.raw`style=\{\{[^}]*?\b(?:color|background(?:Color|Image)?|border\w*|fontFamily|fontSize|fontWeight|boxSh[a]dow)\s*:|style="[^"]*?\b(?:color|background(?:-color)?|border[\w-]*|font-family|font-size|font-weight|box-sh[a]dow)\s*:`,
    ),
  },
];

/** Los valores sueltos de un archivo: «archivo:línea: valor (motivo)». */
export function buscarValoresSueltos(archivo: string, texto: string, contexto: Contexto): string[] {
  const hallazgos: string[] = [];
  texto.split("\n").forEach((linea, i) => {
    for (const regla of REGLAS) {
      for (const coincidencia of linea.matchAll(regla.patron)) {
        if (regla.prohibe && !regla.prohibe(coincidencia, contexto)) continue;
        hallazgos.push(`${archivo}:${i + 1}: ${coincidencia[0].trim()} (${regla.motivo})`);
      }
    }
  });
  return hallazgos;
}

const LOGO = "public/marca/tracker.svg";
// Armado al correr: este archivo no puede llevar el lima escrito.
const LIMA = new RegExp(["c2", "f6", "49"].join(""), "gi");

/** El verde lima del logo fuera de web/public/marca/tracker.svg. */
export function buscarLima(archivo: string, texto: string): string[] {
  if (archivo === LOGO) return [];
  const hallazgos: string[] = [];
  texto.split("\n").forEach((linea, i) => {
    for (const coincidencia of linea.matchAll(LIMA)) {
      hallazgos.push(`${archivo}:${i + 1}: ${coincidencia[0]} (el lima solo vive en ${LOGO})`);
    }
  });
  return hallazgos;
}
