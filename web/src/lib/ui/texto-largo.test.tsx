// @vitest-environment happy-dom
// sistema-de-diseno, R25: el texto largo se parte en líneas, no se trunca.
import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";

import { cleanup, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { Check, LayoutGrid, Package } from "lucide-react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { Boton } from "./Boton";
import { Campo } from "./Campo";
import { ChipEstado } from "./ChipEstado";
import { EncabezadoPagina } from "./EncabezadoPagina";
import { MarcoApp } from "./MarcoApp";
import { montarConRouter } from "./prueba/router";

afterEach(cleanup);

const LARGO = "Transportes y Logística del Bajío Norte, S.A. de C.V.";
const PARTE = "wrap-break-word";
const RECORTA =
  /(?:^|[\s"'`:])(truncate|line-clamp-\d+|whitespace-nowrap|text-ellipsis)(?=[\s"'`])/g;

/** El primer antecesor (o el mismo elemento) que parte el texto. */
const quienParte = (elemento: Element | null) => elemento?.closest(`.${PARTE}`) ?? null;

function recortes(archivo: string, texto: string): string[] {
  return texto
    .split("\n")
    .flatMap((linea, i) =>
      [...linea.matchAll(RECORTA)].map(([, clase]) => `${archivo}:${i + 1}: ${clase}`),
    );
}

describe("R25: el texto largo se parte", () => {
  it("R25: ninguna utilidad de tokens.css recorta el texto", () => {
    const tokens = readFileSync(join(import.meta.dirname, "../../styles/tokens.css"), "utf8");
    const hallazgos = tokens
      .split("\n")
      .flatMap((linea, i) =>
        [...linea.matchAll(/white-space:\s*nowrap|text-overflow|line-clamp/g)].map(
          () => `${i + 1}: ${linea.trim()}`,
        ),
      );
    expect(hallazgos).toEqual([]);
  });

  it("R25: ningún archivo de lib/ui trunca ni impide el salto de línea", () => {
    const UI = import.meta.dirname;
    const archivos = readdirSync(UI, { recursive: true, withFileTypes: true })
      .filter((e) => e.isFile() && /\.tsx?$/.test(e.name) && !/\.test\.tsx?$/.test(e.name))
      .map((e) => join(e.parentPath, e.name));
    const hallazgos = archivos.flatMap((ruta) =>
      recortes(relative(UI, ruta), readFileSync(ruta, "utf8")),
    );
    expect(hallazgos).toEqual([]);
  });

  it("R25: la revisión detecta truncate, line-clamp y whitespace-nowrap", () => {
    expect(
      recortes("a.tsx", 'const c = "truncate px-2 line-clamp-2 md:whitespace-nowrap"'),
    ).toEqual(["a.tsx:1: truncate", "a.tsx:1: line-clamp-2", "a.tsx:1: whitespace-nowrap"]);
    expect(recortes("a.tsx", 'const c = "wrap-break-word min-w-0"')).toEqual([]);
  });

  it("R25: título, miga, botón, chip y etiqueta de campo parten su texto", async () => {
    await montarConRouter(() => (
      <>
        <EncabezadoPagina titulo={LARGO} miga={`Clientes / ${LARGO}`} />
        <Boton>{`Guardar seguimiento de ${LARGO}`}</Boton>
        <ChipEstado tono="neutro" icono={Check}>
          {`Sin GPS en ${LARGO}`}
        </ChipEstado>
        <Campo tipo="texto" etiqueta={`Cliente: ${LARGO}`} />
      </>
    ));
    expect(quienParte(screen.getByRole("heading", { level: 1 }))).toBeTruthy();
    expect(quienParte(screen.getByText(`Clientes / ${LARGO}`))).toBeTruthy();
    const boton = quienParte(screen.getByText(`Guardar seguimiento de ${LARGO}`));
    expect(boton?.classList.contains("max-w-full")).toBe(true);
    expect(quienParte(screen.getByText(`Sin GPS en ${LARGO}`))).toBeTruthy();
    expect(quienParte(screen.getByText(`Cliente: ${LARGO}`))).toBeTruthy();
  });

  it("R25: el nombre del destino en su tooltip y en «Más» se parte", async () => {
    const largo = `Seguimiento en vivo de ${LARGO}`;
    const destinos = [
      [
        { nombre: "Inicio", a: "/inicio", icono: LayoutGrid },
        { nombre: "Viajes", a: "/viajes", icono: Package },
        { nombre: "Despacho", a: "/despacho", icono: Package },
        { nombre: "Bitácora", a: "/bitacora", icono: Package },
        { nombre: "KPIs", a: "/kpis", icono: Package },
        { nombre: largo, a: "/seguimiento", icono: Package },
      ],
    ];
    await montarConRouter(() => (
      <MarcoApp
        usuario={{ nombre: "Ana Pérez" }}
        destinos={destinos}
        alAbrirMiCuenta={vi.fn()}
        alCerrarSesion={vi.fn()}
      >
        <p>Contenido</p>
      </MarcoApp>
    ));
    screen.getByRole("link", { name: largo }).focus();
    const tooltip = await screen.findByText(largo, { selector: '[data-slot="tooltip-content"]' });
    expect(quienParte(tooltip)).toBeTruthy();
    await userEvent.setup().click(screen.getByRole("button", { name: "Más" }));
    const menu = await screen.findByRole("menu");
    expect(quienParte(within(menu).getByText(largo))).toBeTruthy();
  });
});
