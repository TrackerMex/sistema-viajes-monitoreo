// @vitest-environment happy-dom
// sistema-de-diseno, R22: EncabezadoPagina.
import { cleanup, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import { Boton } from "./Boton";
import { EncabezadoPagina } from "./EncabezadoPagina";
import { montarConRouter } from "./prueba/router";

afterEach(cleanup);

const clases = (elemento: Element | null | undefined) =>
  elemento?.getAttribute("class")?.split(/\s+/) ?? [];

describe("R22: EncabezadoPagina", () => {
  it("R22: el título es un h1 en titulo-pagina 500, nunca semibold ni negrita", async () => {
    await montarConRouter(() => <EncabezadoPagina titulo="Viajes" />);
    const titulo = screen.getByRole("heading", { level: 1, name: "Viajes" });
    expect(clases(titulo)).toEqual(expect.arrayContaining(["text-titulo-pagina", "font-medium"]));
    expect(clases(titulo).filter((c) => /font-(semibold|bold)/.test(c))).toEqual([]);
  });

  it("R22: miga encima en etiqueta mayúsculas texto-tenue y descripción debajo en cuerpo texto-tenue", async () => {
    await montarConRouter(() => (
      <EncabezadoPagina
        titulo="Despacho"
        miga="Operación / Despacho"
        descripcion="Lo que necesita una decisión hoy."
      />
    ));
    const titulo = screen.getByRole("heading", { level: 1, name: "Despacho" });
    const miga = screen.getByText("Operación / Despacho");
    const descripcion = screen.getByText("Lo que necesita una decisión hoy.");
    expect(clases(miga)).toEqual(
      expect.arrayContaining(["text-etiqueta", "uppercase", "text-texto-tenue"]),
    );
    expect(clases(descripcion)).toEqual(
      expect.arrayContaining(["text-cuerpo", "text-texto-tenue"]),
    );
    expect(miga.compareDocumentPosition(titulo) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(
      titulo.compareDocumentPosition(descripcion) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();
  });

  it("R22: sin miga ni descripción no dibuja nada encima ni debajo", async () => {
    await montarConRouter(() => <EncabezadoPagina titulo="Viajes" />);
    const titulo = screen.getByRole("heading", { level: 1, name: "Viajes" });
    expect(titulo.parentElement?.children).toHaveLength(1);
  });

  it("R22: «Volver» antes del título es un enlace borde solo con ChevronLeft y el nombre que recibe", async () => {
    await montarConRouter(() => (
      <EncabezadoPagina titulo="TM-0001" volver={{ a: "/inicio", etiqueta: "Volver a Viajes" }} />
    ));
    const volver = screen.getByRole("link", { name: "Volver a Viajes" });
    const titulo = screen.getByRole("heading", { level: 1 });
    expect(volver.getAttribute("href")).toBe("/inicio");
    expect(clases(volver)).toEqual(expect.arrayContaining(["border-borde-control", "size-11"]));
    expect(clases(volver.querySelector("svg"))).toContain("lucide-chevron-left");
    expect(volver.compareDocumentPosition(titulo) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  });

  it("R22: las herramientas van a la derecha desde lg y en filas si no caben", async () => {
    await montarConRouter(() => (
      <EncabezadoPagina titulo="Viajes" herramientas={<Boton>Planificar viaje</Boton>} />
    ));
    const herramientas = screen.getByRole("button", { name: "Planificar viaje" }).parentElement;
    expect(clases(herramientas)).toEqual(expect.arrayContaining(["flex", "flex-wrap", "gap-3"]));
    const fila = herramientas?.parentElement;
    expect(clases(fila)).toEqual(
      expect.arrayContaining([
        "flex",
        "flex-col",
        "gap-4",
        "lg:flex-row",
        "lg:items-end",
        "lg:justify-between",
      ]),
    );
  });

  it("R22: el título largo se parte", async () => {
    await montarConRouter(() => (
      <EncabezadoPagina titulo="Transportes y Logística del Bajío Norte, S.A. de C.V." />
    ));
    const titulo = screen.getByRole("heading", { level: 1 });
    expect(clases(titulo)).toContain("wrap-break-word");
    expect(clases(titulo)).not.toContain("truncate");
  });
});
