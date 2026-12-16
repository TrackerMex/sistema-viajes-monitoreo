// @vitest-environment happy-dom
// migracion-auth-roles, R33: Clerk que no carga y GET /api/v2/auth/yo que falla.
import { act, fireEvent, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { LIMITE_DE_CARGA_DE_CLERK } from "./aplicacion";
import { falso } from "./prueba/clerk-falso";
import {
  YO,
  error,
  montar,
  respuestas,
  usarEntornoDePrueba,
  yo,
  type Respuesta,
} from "./prueba/entorno";

vi.mock("@clerk/react", async () => (await import("./prueba/clerk-falso")).moduloFalso);

usarEntornoDePrueba();

const SIN_CLERK =
  "No se pudo conectar con el servicio de inicio de sesión. Vuelve a intentarlo en unos minutos.";
const SIN_SESION = "No se pudo cargar tu sesión. Revisa tu conexión y vuelve a intentar.";

describe("R33: Clerk no carga", () => {
  it("R33: sin VITE_CLERK_PUBLISHABLE_KEY avisa sin montar Clerk y «Reintentar» recarga", () => {
    const { recargar } = montar("/inicio", "");
    expect(screen.getByText(SIN_CLERK)).toBeTruthy();
    expect(falso.proveedor).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Reintentar" }));
    expect(recargar).toHaveBeenCalledTimes(1);
  });

  it("R33: si Clerk no carga en 10 s avisa", () => {
    expect(LIMITE_DE_CARGA_DE_CLERK).toBe(10_000);
    vi.useFakeTimers();
    falso.poner({ isLoaded: false, isSignedIn: false, sessionId: null, status: "loading" });
    const { recargar } = montar("/inicio");
    act(() => vi.advanceTimersByTime(9_999));
    expect(screen.queryByText(SIN_CLERK)).toBeNull();
    expect(screen.getByText("Cargando tu sesión…")).toBeTruthy();
    act(() => vi.advanceTimersByTime(1));
    expect(screen.getByText(SIN_CLERK)).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Reintentar" }));
    expect(recargar).toHaveBeenCalledTimes(1);
  });

  it("R33: si el script de Clerk falla avisa sin esperar", () => {
    falso.poner({ isLoaded: false, isSignedIn: false, sessionId: null, status: "error" });
    montar("/inicio");
    expect(screen.getByText(SIN_CLERK)).toBeTruthy();
    expect(screen.getByRole("button", { name: "Reintentar" })).toBeTruthy();
  });
});

describe("R33: GET /api/v2/auth/yo falla", () => {
  const casos: [string, Respuesta][] = [
    ["un 503", error(503, "base_no_disponible")],
    ["un 500", error(500, "error_interno")],
    ["la red", "red"],
  ];
  for (const [caso, respuesta] of casos) {
    for (const [ruta, titulo] of [
      ["/inicio", /^(Buenos días|Buenas tardes|Buenas noches), Ana Pérez$/],
      ["/", /^(Buenos días|Buenas tardes|Buenas noches), Ana Pérez$/],
    ] as const) {
      it(`R33: si falla por ${caso} en ${ruta} avisa y «Reintentar» vuelve a pedirla`, async () => {
        respuestas.set(YO, respuesta);
        montar(ruta);
        expect(await screen.findByText(SIN_SESION)).toBeTruthy();
        expect(screen.queryByRole("heading", { name: titulo })).toBeNull();
        respuestas.set(YO, yo("admin"));
        fireEvent.click(screen.getByRole("button", { name: "Reintentar" }));
        expect(await screen.findByRole("heading", { name: titulo })).toBeTruthy();
      });
    }
  }
});
