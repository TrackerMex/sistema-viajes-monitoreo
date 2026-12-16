// @vitest-environment happy-dom
// migracion-convivencia-lectura, R22–R24: MarcoDeUsuario conecta useFase() con
// MarcoApp.aviso y oculta la línea cuando escritura_nativa es true.
import { screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import type { RespuestaFase } from "../api/fase";
import { YO, montar, respuestas, usarEntornoDePrueba, yo } from "./prueba/entorno";

vi.mock("@clerk/react", async () => (await import("./prueba/clerk-falso")).moduloFalso);

usarEntornoDePrueba();

const FASE = "/api/v2/fase";

describe("R22–R24: MarcoDeUsuario y la línea de fase", () => {
  it("R22: con escritura_nativa=false muestra la línea arriba del encabezado", async () => {
    const haceTresMin = new Date(Date.now() - 3 * 60_000).toISOString();
    respuestas.set(YO, yo("admin"));
    respuestas.set(FASE, {
      estado: 200,
      cuerpo: {
        escritura_nativa: false,
        solo_lectura: true,
        ultimo_refresco: haceTresMin,
        atrasado: false,
      } satisfies RespuestaFase,
    });

    montar("/inicio");

    expect(await screen.findByRole("heading", { name: "Inicio" })).toBeTruthy();
    expect(await screen.findByText(/Solo lectura\. Datos .* \(hace 3 min\)\./)).toBeTruthy();
  });

  it("R22: con escritura_nativa=true no muestra la línea ni la hora del último refresco", async () => {
    respuestas.set(YO, yo("cliente_editor"));
    respuestas.set(FASE, {
      estado: 200,
      cuerpo: {
        escritura_nativa: true,
        solo_lectura: false,
        ultimo_refresco: "2026-12-16T10:42:00-06:00",
        atrasado: false,
      } satisfies RespuestaFase,
    });

    montar("/mis-viajes");

    expect(await screen.findByRole("heading", { name: "Mis viajes" })).toBeTruthy();
    expect(screen.queryByText(/Solo lectura/)).toBeNull();
    expect(screen.queryByText(/10:42/)).toBeNull();
  });
});
