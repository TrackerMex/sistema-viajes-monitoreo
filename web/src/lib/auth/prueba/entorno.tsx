// Solo pruebas (migracion-auth-roles, R26–R34): la API falsa, el montaje de la
// aplicación con un router en memoria y la limpieza entre pruebas.
import { QueryClient } from "@tanstack/react-query";
import { createMemoryHistory } from "@tanstack/react-router";
import { cleanup, configure, render } from "@testing-library/react";
import { afterEach, beforeAll, beforeEach, vi } from "vitest";

import { crearRouter } from "../../../router";
import { Aplicacion, cargarClerk } from "../aplicacion";
import { falso } from "./clerk-falso";

export const YO = "/api/v2/auth/yo";

export type Respuesta = { estado: number; cuerpo: unknown } | "red" | "pendiente";

/** Lo que responde la API falsa, por ruta. Fuera de aquí: 404. */
export const respuestas = new Map<string, Respuesta>();

export const fetchFalso = vi.fn(
  async (entrada: RequestInfo | URL, _init?: RequestInit): Promise<Response> => {
    const respuesta = respuestas.get(String(entrada)) ?? { estado: 404, cuerpo: {} };
    if (respuesta === "red") throw new TypeError("Failed to fetch");
    if (respuesta === "pendiente") return new Promise<Response>(() => {});
    return new Response(JSON.stringify(respuesta.cuerpo), {
      status: respuesta.estado,
      headers: { "Content-Type": "application/json" },
    });
  },
);

/** Rutas pedidas a la API falsa, en orden. */
export function rutasPedidas(): string[] {
  return fetchFalso.mock.calls.map(([entrada]) => String(entrada));
}

export type Rol = "admin" | "monitorista" | "cliente_editor" | "cliente_lector";

export function yo(rol: Rol, nombre = "Ana Pérez"): Respuesta {
  const clientes = rol.startsWith("cliente") ? [{ id: 1, nombre: "Transportes Uno" }] : [];
  return {
    estado: 200,
    cuerpo: { usuario: { nombre, correo: "ana@example.com", rol, clientes } },
  };
}

export function error(estado: number, code: string): Respuesta {
  return { estado, cuerpo: { error: { code, message: "mensaje de la API" } } };
}

export function montar(ruta: string, clavePublicable = "clave-publicable-de-prueba") {
  const queryClient = new QueryClient();
  const router = crearRouter(queryClient, createMemoryHistory({ initialEntries: [ruta] }));
  const recargar = vi.fn();
  render(
    <Aplicacion
      clavePublicable={clavePublicable}
      router={router}
      queryClient={queryClient}
      recargar={recargar}
    />,
  );
  return { router, queryClient, recargar };
}

/**
 * Clerk con sesión, API vacía y fetch falso antes de cada prueba. El chunk de
 * Clerk se precarga una vez (sistema-de-diseno, R34): así la aplicación lo
 * monta en el mismo paso, como cuando ya está en memoria.
 */
export function usarEntornoDePrueba() {
  // La primera prueba de cada archivo paga la carga inicial de la aplicación
  // (Clerk, sesión y consultas del marco); con la máquina ocupada eso pasa del
  // segundo por defecto de waitFor/findBy y la prueba falla en «cargando» sin
  // que la pantalla esté rota. Se sube a 4 s, por debajo del límite de 5 s por
  // prueba de Vitest: un cuelgue real sigue fallando a tiempo, con su mensaje.
  configure({ asyncUtilTimeout: 4000 });
  beforeAll(() => cargarClerk());
  beforeEach(() => {
    falso.reiniciar();
    falso.proveedor = null;
    falso.signIn = null;
    respuestas.clear();
    // openapi-fetch llama con un Request. El doble sigue registrando la
    // ruta y las cabeceras efectivas para las pruebas de la sesión.
    vi.stubGlobal("fetch", (entrada: RequestInfo | URL, init?: RequestInit) => {
      if (!(entrada instanceof Request)) return fetchFalso(entrada, init);
      const url = new URL(entrada.url);
      return fetchFalso(url.pathname + url.search, {
        headers: entrada.headers,
        method: entrada.method,
      });
    });
  });
  afterEach(() => {
    cleanup();
    vi.useRealTimers();
    vi.clearAllMocks();
    vi.unstubAllGlobals();
  });
}
