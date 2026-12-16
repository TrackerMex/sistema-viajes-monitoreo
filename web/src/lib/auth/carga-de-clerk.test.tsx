// @vitest-environment happy-dom
// sistema-de-diseno, R30 y R31: Clerk llega en un chunk aparte con import();
// mientras llega se ve «Cargando tu sesión…», y si no llega (o Clerk no
// termina de cargar) a los 10 s desde el montaje avisa.
import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";

import { QueryClient } from "@tanstack/react-query";
import { createMemoryHistory } from "@tanstack/react-router";
import { act, fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { crearRouter } from "../../router";
import { Aplicacion, LIMITE_DE_CARGA_DE_CLERK, cargarClerk } from "./aplicacion";
import { falso } from "./prueba/clerk-falso";
import { YO, respuestas, usarEntornoDePrueba, yo } from "./prueba/entorno";

vi.mock("@clerk/react", async () => (await import("./prueba/clerk-falso")).moduloFalso);

usarEntornoDePrueba();

const SIN_CLERK =
  "No se pudo conectar con el servicio de inicio de sesión. Vuelve a intentarlo en unos minutos.";

type ModuloClerk = Awaited<ReturnType<typeof cargarClerk>>;

/** Un chunk de Clerk que llega (o falla) cuando la prueba lo dice. */
function chunkPendiente() {
  let resolver: (modulo: ModuloClerk) => void = () => {};
  let fallar: (motivo: Error) => void = () => {};
  const promesa = new Promise<ModuloClerk>((si, no) => {
    resolver = si;
    fallar = no;
  });
  return { cargar: vi.fn(() => promesa), resolver, fallar };
}

function montarCon(cargar: () => Promise<ModuloClerk>, clavePublicable = "clave-de-prueba") {
  const queryClient = new QueryClient();
  const router = crearRouter(queryClient, createMemoryHistory({ initialEntries: ["/inicio"] }));
  const recargar = vi.fn();
  render(
    <Aplicacion
      clavePublicable={clavePublicable}
      router={router}
      queryClient={queryClient}
      recargar={recargar}
      cargarClerk={cargar}
    />,
  );
  return { recargar };
}

describe("R30: Clerk en un chunk aparte", () => {
  it("R30: mientras llega el chunk se ve «Cargando tu sesión…» y Clerk no está montado", async () => {
    respuestas.set(YO, yo("admin"));
    const chunk = chunkPendiente();
    montarCon(chunk.cargar);
    expect(chunk.cargar).toHaveBeenCalled();
    expect(screen.getByText("Cargando tu sesión…")).toBeTruthy();
    expect(falso.proveedor).toBeNull();
    await act(async () => chunk.resolver(await cargarClerk()));
    expect(falso.proveedor).not.toBeNull();
    expect(
      await screen.findByRole("heading", {
        name: /^(Buenos días|Buenas tardes|Buenas noches), Ana Pérez$/,
      }),
    ).toBeTruthy();
  });

  it("R30: sin la clave avisa sin pedir el chunk", () => {
    const chunk = chunkPendiente();
    montarCon(chunk.cargar, "");
    expect(screen.getByText(SIN_CLERK)).toBeTruthy();
    expect(chunk.cargar).not.toHaveBeenCalled();
  });

  it("R30: cargarClerk pide el módulo una sola vez y, ya en memoria, monta Clerk en el mismo paso", async () => {
    const [a, b] = await Promise.all([cargarClerk(), cargarClerk()]);
    expect(a).toBe(b);
    expect(cargarClerk()).toBe(cargarClerk());
    const queryClient = new QueryClient();
    const router = crearRouter(queryClient, createMemoryHistory({ initialEntries: ["/inicio"] }));
    render(
      <Aplicacion clavePublicable="clave-de-prueba" router={router} queryClient={queryClient} />,
    );
    expect(falso.proveedor).not.toBeNull();
  });

  it("R30: solo con-clerk.tsx y la ruta /entrar importan @clerk/ (lo demás va en el bundle principal)", () => {
    const src = join(import.meta.dirname, "../..");
    const importadores = readdirSync(src, { recursive: true, withFileTypes: true })
      .filter((e) => e.isFile() && /\.tsx?$/.test(e.name))
      .map((e) => join(e.parentPath, e.name))
      .filter((ruta) => !/\.test\.tsx?$|\/prueba\//.test(ruta))
      .filter((ruta) => /^import [^;]* from "@clerk\//m.test(readFileSync(ruta, "utf8")))
      .map((ruta) => relative(src, ruta))
      .sort();
    expect(importadores).toEqual(["lib/auth/con-clerk.tsx", "routes/entrar.tsx"]);
  });
});

describe("R31: el chunk de Clerk no llega", () => {
  it("R31: si el chunk no se puede descargar avisa en seguida y «Reintentar» recarga", async () => {
    const chunk = chunkPendiente();
    const { recargar } = montarCon(chunk.cargar);
    await act(async () =>
      chunk.fallar(new TypeError("Failed to fetch dynamically imported module")),
    );
    expect(screen.getByText(SIN_CLERK)).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Reintentar" }));
    expect(recargar).toHaveBeenCalledTimes(1);
  });

  it("R31: si el chunk no llega en 10 s desde el montaje avisa", () => {
    expect(LIMITE_DE_CARGA_DE_CLERK).toBe(10_000);
    vi.useFakeTimers();
    montarCon(chunkPendiente().cargar);
    act(() => vi.advanceTimersByTime(9_999));
    expect(screen.queryByText(SIN_CLERK)).toBeNull();
    expect(screen.getByText("Cargando tu sesión…")).toBeTruthy();
    act(() => vi.advanceTimersByTime(1));
    expect(screen.getByText(SIN_CLERK)).toBeTruthy();
  });

  it("R31: el límite incluye la descarga: chunk a los 6 s y Clerk sin cargar avisa a los 10 s, no a los 16", async () => {
    vi.useFakeTimers();
    falso.poner({ isLoaded: false, isSignedIn: false, sessionId: null, status: "loading" });
    const modulo = await cargarClerk();
    const chunk = chunkPendiente();
    montarCon(chunk.cargar);
    act(() => vi.advanceTimersByTime(6_000));
    await act(async () => chunk.resolver(modulo));
    expect(falso.proveedor).not.toBeNull();
    act(() => vi.advanceTimersByTime(3_999));
    expect(screen.queryByText(SIN_CLERK)).toBeNull();
    act(() => vi.advanceTimersByTime(1));
    expect(screen.getByText(SIN_CLERK)).toBeTruthy();
  });
});
