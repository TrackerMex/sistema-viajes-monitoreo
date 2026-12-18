// @vitest-environment happy-dom
// R22/R24 (motor-reglas, admin): la tabla de reglas valida el umbral junto
// al campo, guarda por fila con su Toast, conserva lo capturado si el
// guardado falla y en solo lectura deshabilita los controles. API simulada.
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { Regla } from "../api/reglas";
import type { ClienteApi } from "../auth/api";
import { ErrorDeApi } from "../api/cliente";
import { ReglasAdmin } from "./ReglasAdmin";
import { Confirmaciones } from "./Toast";

vi.mock("@clerk/react", async () => (await import("../auth/prueba/clerk-falso")).moduloFalso);

const REGLAS: Regla[] = [
  {
    clave: "salida_tarde",
    nombre: "Salida de carga tardía",
    descripcion: "Tramo en curso con salida de carga tardía.",
    condicion: "Salida de carga real − salida de carga programada > umbral",
    umbral: 30,
    unidad: "min",
    activa: true,
    severidad: "media",
  },
  {
    clave: "monitorista_saturado",
    nombre: "Monitorista saturado",
    descripcion: "Un GEO con demasiados tramos activos.",
    condicion: "Tramos activos del GEO > umbral",
    umbral: 40,
    unidad: "tramos",
    activa: false,
    severidad: "media",
  },
];

interface Opciones {
  lectura?: boolean;
  alGuardar?: () => Promise<Regla>;
}

async function montar(opciones: Opciones = {}) {
  const peticiones: Array<{ metodo: string; ruta: string; cuerpo: unknown }> = [];
  const llamada = vi.fn(async (ruta: string, init?: RequestInit) => {
    const metodo = init?.method ?? "GET";
    peticiones.push({
      metodo,
      ruta,
      cuerpo: init?.body ? JSON.parse(String(init.body)) : undefined,
    });
    if (ruta.startsWith("/api/v2/fase")) {
      return {
        escritura_nativa: !(opciones.lectura ?? false),
        solo_lectura: opciones.lectura ?? false,
        ultimo_refresco: "2026-12-16T12:00:00-06:00",
        atrasado: false,
      };
    }
    if (metodo === "PUT") {
      if (opciones.alGuardar) return opciones.alGuardar();
      return { ...REGLAS[0]!, umbral: 45 };
    }
    return { reglas: REGLAS };
  });
  const api = Object.assign(llamada, {
    GET: vi.fn(async (ruta: string, opts?: { signal?: AbortSignal }) => ({
      data: await llamada(ruta, opts?.signal ? { signal: opts.signal } : undefined),
    })),
    PUT: vi.fn(async (ruta: string, opts?: { body?: unknown }) => ({
      data: await llamada(ruta, {
        method: "PUT",
        ...(opts?.body !== undefined ? { body: JSON.stringify(opts.body) } : {}),
      }),
    })),
  }) as unknown as ClienteApi & ReturnType<typeof vi.fn>;
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });
  render(
    <QueryClientProvider client={queryClient}>
      <Confirmaciones>
        <ReglasAdmin api={api} />
      </Confirmaciones>
    </QueryClientProvider>,
  );
  return { peticiones };
}

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

describe("R22: ReglasAdmin", () => {
  it("R22: muestra la tabla y guarda por fila con su Toast", async () => {
    const { peticiones } = await montar({});
    expect(await screen.findByText("Salida de carga tardía")).toBeTruthy();
    expect(screen.getByText(/Salida de carga real − salida de carga programada/)).toBeTruthy();

    const campo = screen.getByLabelText("Umbral de Salida de carga tardía") as HTMLInputElement;
    expect(campo.value).toBe("30");
    fireEvent.change(campo, { target: { value: "45" } });
    fireEvent.click(screen.getAllByRole("button", { name: "Guardar" })[0]!);

    await waitFor(() => expect(peticiones.some((p) => p.metodo === "PUT")).toBe(true));
    const guardado = peticiones.find((p) => p.metodo === "PUT")!;
    // El mock recibe la plantilla de la ruta; el cuerpo lleva la edición de salida_tarde.
    expect(guardado.ruta).toContain("/api/v2/reglas/");
    expect(guardado.cuerpo).toEqual({ umbral: 45, activa: true });
    expect(await screen.findByText("Regla guardada.")).toBeTruthy();
  });

  it("R22: un umbral fuera de rango se marca junto al campo y no se guarda", async () => {
    const { peticiones } = await montar({});
    const campo = (await screen.findByLabelText(
      "Umbral de Salida de carga tardía",
    )) as HTMLInputElement;
    fireEvent.change(campo, { target: { value: "999" } });
    fireEvent.click(screen.getAllByRole("button", { name: "Guardar" })[0]!);
    expect(await screen.findByText("El umbral debe estar entre 5 y 240.")).toBeTruthy();
    expect(peticiones.some((p) => p.metodo === "PUT")).toBe(false);
    expect(campo.value).toBe("999");
  });

  it("R22: en solo lectura el umbral y la activa quedan deshabilitados", async () => {
    await montar({ lectura: true });
    const campo = (await screen.findByLabelText(
      "Umbral de Salida de carga tardía",
    )) as HTMLInputElement;
    expect(campo.disabled).toBe(true);
    expect(screen.getByText(/Modo solo lectura/)).toBeTruthy();
  });

  it("R24: si el guardado falla, conserva lo capturado y ofrece Reintentar", async () => {
    let intentos = 0;
    const { peticiones } = await montar({
      alGuardar: async () => {
        intentos += 1;
        if (intentos === 1) throw new ErrorDeApi(500, "error_interno", "fallo al guardar");
        return { ...REGLAS[0]!, umbral: 45 };
      },
    });
    const campo = (await screen.findByLabelText(
      "Umbral de Salida de carga tardía",
    )) as HTMLInputElement;
    fireEvent.change(campo, { target: { value: "45" } });
    fireEvent.click(screen.getAllByRole("button", { name: "Guardar" })[0]!);
    expect(await screen.findByText("fallo al guardar")).toBeTruthy();
    expect(campo.value).toBe("45");

    fireEvent.click(screen.getByRole("button", { name: "Reintentar" }));
    expect(await screen.findByText("Regla guardada.")).toBeTruthy();
    expect(peticiones.filter((p) => p.metodo === "PUT")).toHaveLength(2);
  });
});
