// sistema-de-diseno, R26: contraste AA con los valores de tokens.css. Los
// pares salen de las tablas de la spec (design.md, «Contraste») y de los mapas
// de variantes y tonos de los componentes (los de tracker y los cva de
// lib/ui/shadcn/), no de una lista aparte.
import { readdirSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

import { VARIANTES_BOTON } from "../lib/ui/Boton";
import { TONOS_AVISO } from "../lib/ui/Aviso";
import { TONOS_CHIP } from "../lib/ui/ChipEstado";
import { badgeVariants } from "../lib/ui/shadcn/badge";
import { buttonVariants } from "../lib/ui/shadcn/button";
import { TONOS_TARJETA } from "../lib/ui/Tarjeta";
import { leerTokens } from "../lib/ui/tokens";
import { codigos, leer, tablaCon, tokensCss, WEB } from "./prueba/documento";

interface Par {
  /** El color de adelante (texto, borde, ícono o indicador). */
  frente: string;
  fondo: string;
  minimo: 4.5 | 3;
  origen: string;
}

/** Los colores de tokens.css por nombre corto, con los alias de shadcn resueltos. */
function colores(css: string): Record<string, string> {
  const tokens = leerTokens(css);
  const resolver = (valor: string): string => {
    const alias = /^var\((--[\w-]+)\)$/.exec(valor)?.[1];
    return alias ? resolver(tokens[alias] ?? "") : valor;
  };
  return Object.fromEntries(
    Object.entries(tokens)
      .filter(([nombre]) => nombre.startsWith("--color-"))
      .map(([nombre, valor]) => [nombre.slice("--color-".length), resolver(valor)]),
  );
}

function luminancia(hex: string): number {
  const canales = (hex.replace("#", "").match(/../g) ?? []).map((c) => parseInt(c, 16) / 255);
  const [r = 0, g = 0, b = 0] = canales.map((c) =>
    c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4,
  );
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** Razón de contraste WCAG 2.x. */
export function razon(a: string, b: string): number {
  const [claro, oscuro] = [luminancia(a), luminancia(b)].sort((x, y) => y - x) as [number, number];
  return (claro + 0.05) / (oscuro + 0.05);
}

/** Los pares de las tablas «Pares de texto» y «Pares no textuales» de design.md. */
function paresDeLaSpec(md: string): Par[] {
  const pares: Par[] = [];
  const tablas: [string[], 4.5 | 3][] = [
    [["Texto", "Fondos"], 4.5],
    [["Elemento", "Fondos"], 3],
  ];
  for (const [columnas, minimo] of tablas) {
    for (const [celdaFrente = "", celdaFondos = ""] of tablaCon(md, columnas).filas) {
      for (const frente of codigos(celdaFrente)) {
        for (const fondo of codigos(celdaFondos)) {
          const real = fondo === "*-bg" ? `${frente}-bg` : fondo;
          pares.push({ frente, fondo: real, minimo, origen: `design.md: ${celdaFrente}` });
        }
      }
    }
  }
  return pares;
}

/** Bordes que no marcan un control (separan superficies): no piden 3:1. */
const DECORATIVOS = new Set(["borde", "separador", "transparent"]);

/**
 * Los pares de una cadena de clases: por cada estado (sin prefijo, hover:,
 * disabled:…), su texto sobre su fondo (o, sin fondo, sobre `fondo` y
 * `tarjeta`) y su borde, si marca el control.
 */
function paresDeClases(origen: string, clases: string, conocidos: Set<string>): Par[] {
  const porEstado = new Map<string, { bg?: string; text?: string; border?: string }>();
  for (const clase of clases.split(/\s+/)) {
    const partes = /^((?:[\w-]+(?:\[[\w=-]+\])?:)*)(bg|text|border)-([\w-]+)$/.exec(clase);
    if (!partes) continue;
    const [, estado = "", tipo = "", nombre = ""] = partes;
    if (!conocidos.has(nombre)) continue;
    const actual = porEstado.get(estado) ?? {};
    actual[tipo as "bg" | "text" | "border"] = nombre;
    porEstado.set(estado, actual);
  }
  const base = porEstado.get("") ?? {};
  const pares: Par[] = [];
  for (const [estado, propio] of porEstado) {
    // El pseudo-elemento de la navegación es un indicador, no un fondo del texto.
    if (estado.endsWith("before:") && propio.bg) {
      for (const fondo of ["tarjeta", "fondo"]) {
        pares.push({ frente: propio.bg, fondo, minimo: 3, origen: `${origen} ${estado}` });
      }
      continue;
    }
    const bg = propio.bg ?? base.bg;
    const fondos = bg ? [bg] : ["fondo", "tarjeta"];
    const texto = propio.text ?? base.text;
    const borde = propio.border ?? base.border;
    for (const fondo of fondos) {
      const donde = `${origen} ${estado || "(normal)"}`;
      if (texto) pares.push({ frente: texto, fondo, minimo: 4.5, origen: donde });
      if (borde && !DECORATIVOS.has(borde))
        pares.push({ frente: borde, fondo, minimo: 3, origen: donde });
    }
  }
  return pares;
}

function paresDeLosComponentes(conocidos: Set<string>): Par[] {
  const mapas: [string, string][] = [
    ...Object.entries(VARIANTES_BOTON).map(([v, c]) => [`Boton ${v}`, c] as [string, string]),
    ...Object.entries(TONOS_CHIP).map(([t, c]) => [`ChipEstado ${t}`, c] as [string, string]),
    ...Object.entries(TONOS_TARJETA).map(([t, c]) => [`Tarjeta ${t}`, c] as [string, string]),
    ...Object.entries(TONOS_AVISO).flatMap(([t, { clases, icono }]) => [
      [`Aviso ${t}`, clases] as [string, string],
      [`Aviso ${t} (ícono)`, `${clases.replace(/\btext-texto\b/, "")} ${icono}`] as [
        string,
        string,
      ],
    ]),
    ["badge contador", badgeVariants({ variant: "contador" })],
    ["button icon", buttonVariants({ size: "icon" })],
  ];
  return mapas.flatMap(([origen, clases]) => paresDeClases(origen, clases, conocidos));
}

function fallas(pares: Par[], tabla: Record<string, string>): string[] {
  return pares.flatMap(({ frente, fondo, minimo, origen }) => {
    const [a, b] = [tabla[frente], tabla[fondo]];
    if (!a || !b) return [`${origen}: ${frente} sobre ${fondo}: falta el token`];
    const r = razon(a, b);
    return r < minimo
      ? [`${origen}: ${frente} sobre ${fondo} da ${r.toFixed(2)}:1 (mínimo ${minimo}:1)`]
      : [];
  });
}

describe("R26: contraste AA", () => {
  const tabla = colores(tokensCss());
  const conocidos = new Set(Object.keys(tabla));

  it("R26: los pares de la tabla de design.md pasan 4.5:1 (texto) y 3:1 (no textuales)", () => {
    const pares = paresDeLaSpec(leer("specs/sistema-de-diseno/design.md"));
    expect(pares).toHaveLength(47);
    expect(fallas(pares, tabla)).toEqual([]);
  });

  it("R26: los pares de los mapas de los componentes y de los cva de shadcn pasan", () => {
    const pares = paresDeLosComponentes(conocidos);
    expect(pares.length).toBeGreaterThan(20);
    expect(fallas(pares, tabla)).toEqual([]);
  });

  it("R26: las clases fijas de los controles, avatar, destinos, menús y tooltip también pasan", () => {
    const ui = join(WEB, "src/lib/ui");
    const archivos = readdirSync(ui, { recursive: true, encoding: "utf8" }).filter(
      (ruta) => ruta.endsWith(".tsx") && !ruta.endsWith(".test.tsx") && !ruta.startsWith("prueba/"),
    );
    const pares = archivos.flatMap((ruta) => {
      const codigo = leer(`web/src/lib/ui/${ruta}`);
      return [...codigo.matchAll(/"([^"\n]+)"/g)].flatMap(([, clases = ""]) =>
        paresDeClases(ruta, clases, conocidos),
      );
    });
    expect(pares).toContainEqual(
      expect.objectContaining({
        origen: "shadcn/tooltip.tsx (normal)",
        frente: "blanco",
        fondo: "negro",
      }),
    );
    expect(pares).toContainEqual(
      expect.objectContaining({
        origen: "MarcoApp.tsx aria-[current=page]:",
        frente: "acento",
        fondo: "fondo",
      }),
    );
    expect(fallas(pares, tabla)).toEqual([]);
  });

  it("R26: los alias de shadcn se resuelven a su token", () => {
    expect(tabla["primary"]).toBe(tabla["acento"]);
    expect(tabla["muted-foreground"]).toBe(tabla["texto-tenue"]);
    expect(tabla["destructive"]).toBe(tabla["retraso"]);
  });

  it("R26: la revisión nombra el par que no pasa y mide uno que no está en la tabla", () => {
    expect(razon("#FFFFFF", "#000000")).toBeCloseTo(21, 5);
    expect(razon("#5B41F2", "#FFFFFF")).toBeCloseTo(6.03, 2);
    const falso = { ...tabla, "riesgo-punto": "#F79009" };
    const conocidosFalso = new Set([...conocidos, "riesgo-punto"]);
    expect(
      fallas(
        paresDeClases("Prueba", "bg-fondo text-riesgo-punto border-borde-control", conocidosFalso),
        falso,
      ),
    ).toEqual(["Prueba (normal): riesgo-punto sobre fondo da 2.35:1 (mínimo 4.5:1)"]);
    expect(
      fallas(paresDeClases("Prueba", "text-texto-tenue hover:bg-control", conocidos), tabla),
    ).toEqual([]);
    expect(
      paresDeClases("Prueba", "text-texto-tenue hover:bg-control", conocidos).map((p) => p.fondo),
    ).toEqual(["fondo", "tarjeta", "control"]);
  });
});
