// @vitest-environment happy-dom
import { afterEach, expect, expectTypeOf, it, vi } from "vitest";

import { crearClienteApi } from "../auth/api";
import type { components } from "./tipos";

afterEach(() => {
  vi.unstubAllGlobals();
});

function sesion(responder: (peticion: Request) => Promise<Response>) {
  const obtenerToken = vi.fn(async () => "sesion-local");
  const alPerderLaSesion = vi.fn();
  const enviar = vi.fn(responder);
  vi.stubGlobal("fetch", enviar);
  return {
    api: crearClienteApi({ obtenerToken, alPerderLaSesion }),
    obtenerToken,
    alPerderLaSesion,
    enviar,
  };
}

it("R28: el cliente tipado sustituye el id y consulta con el token de Clerk", async () => {
  const { api, enviar } = sesion(async () => Response.json({ viaje: { id: 42 } }));
  const { data } = await api.GET("/api/v2/viajes/{id}", { params: { path: { id: "42" } } });
  type Detalle = components["schemas"]["DetalleDeViaje"] | undefined;
  expectTypeOf(data).toMatchTypeOf<Detalle>();
  expectTypeOf<Detalle>().toMatchTypeOf<typeof data>();
  expect(data?.viaje.id).toBe(42);
  const peticion = enviar.mock.calls[0]![0];
  expect(new URL(peticion.url).pathname).toBe("/api/v2/viajes/42");
  expect(peticion.headers.get("Authorization")).toBe("Bearer sesion-local");
  expect(peticion.headers.get("Accept")).toBe("application/json");
});

it("R28: dos 401 concurrentes cierran una sola vez y bloquean nuevas llamadas", async () => {
  const { api, enviar, alPerderLaSesion } = sesion(async () => new Response(null, { status: 401 }));
  const resultados = await Promise.allSettled([
    api.GET("/api/v2/auth/yo"),
    api.GET("/api/v2/viajes"),
  ]);
  for (const resultado of resultados) {
    expect(resultado).toMatchObject({
      status: "rejected",
      reason: { estado: 401, codigo: "sin_sesion" },
    });
  }
  await expect(api("/api/v2/auth/yo")).rejects.toMatchObject({ estado: 401 });
  expect(alPerderLaSesion).toHaveBeenCalledTimes(1);
  expect(enviar).toHaveBeenCalledTimes(2);
});

it("R28: los errores de API y de red conservan la sesión", async () => {
  const { api, enviar, alPerderLaSesion } = sesion(async () =>
    Response.json({ error: { code: "sin_permiso", message: "Sin acceso." } }, { status: 403 }),
  );
  await expect(api.GET("/api/v2/viajes")).rejects.toMatchObject({
    estado: 403,
    codigo: "sin_permiso",
    message: "Sin acceso.",
  });
  enviar.mockRejectedValueOnce(new TypeError("red"));
  await expect(api.GET("/api/v2/auth/yo")).rejects.toMatchObject({
    estado: 0,
    codigo: "sin_conexion",
  });
  expect(alPerderLaSesion).not.toHaveBeenCalled();
});

it("R28: no adjunta el token de Clerk a una URL de otro origen", async () => {
  const { api, obtenerToken, enviar } = sesion(async () => new Response());
  await expect(api.GET("/api/v2/auth/yo", { baseUrl: "https://otro.example" })).rejects.toThrow();
  expect(obtenerToken).not.toHaveBeenCalled();
  expect(enviar).not.toHaveBeenCalled();
});

it("R24: un 503 solo_lectura avisa para refrescar la fase de inmediato y otros 503 no", async () => {
  const alResponderSoloLectura = vi.fn();
  const enviar = vi
    .fn()
    .mockResolvedValueOnce(
      Response.json(
        { error: { code: "solo_lectura", message: "La aplicación está en modo de solo lectura." } },
        { status: 503 },
      ),
    )
    .mockResolvedValueOnce(
      Response.json(
        { error: { code: "base_no_disponible", message: "Sin base." } },
        { status: 503 },
      ),
    );
  vi.stubGlobal("fetch", enviar);

  const api = crearClienteApi({
    obtenerToken: async () => "sesion-local",
    alPerderLaSesion: vi.fn(),
    alResponderSoloLectura,
  });

  await expect(api("/api/v2/viajes")).rejects.toMatchObject({
    estado: 503,
    codigo: "solo_lectura",
  });
  expect(alResponderSoloLectura).toHaveBeenCalledTimes(1);

  await expect(api("/api/v2/viajes")).rejects.toMatchObject({
    estado: 503,
    codigo: "base_no_disponible",
  });
  expect(alResponderSoloLectura).toHaveBeenCalledTimes(1);
});
