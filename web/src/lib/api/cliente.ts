// migracion-lectura-viajes, R28. Una instancia por sesión de Clerk.
import createClient from "openapi-fetch";

import type { paths } from "./tipos";

/** Respuesta de error de la API: `{ error: { code, message } }`. */
interface CuerpoDeError {
  error?: { code?: unknown; message?: unknown };
}

export class ErrorDeApi extends Error {
  /** Estado HTTP; 0 si no hubo respuesta (la red). */
  readonly estado: number;
  /** `error.code` de la API, o `sin_conexion` / `sin_sesion` / `desconocido`. */
  readonly codigo: string;

  constructor(estado: number, codigo: string, mensaje: string) {
    super(mensaje);
    this.name = "ErrorDeApi";
    this.estado = estado;
    this.codigo = codigo;
  }
}

export interface OpcionesDelCliente {
  /** `getToken()` de Clerk. */
  obtenerToken: () => Promise<string | null>;
  /** Se llama una sola vez, con el primer 401 o sin token. */
  alPerderLaSesion: () => void | Promise<void>;
  /** Se llama ante 503 `solo_lectura` para refrescar la fase de inmediato (R24). */
  alResponderSoloLectura?: () => void;
}

export function crearCliente({
  obtenerToken,
  alPerderLaSesion,
  alResponderSoloLectura,
}: OpcionesDelCliente) {
  const cliente = createClient<paths>({ redirect: "error" });
  let perdida = false;

  const perder = async (): Promise<never> => {
    if (!perdida) {
      perdida = true;
      await alPerderLaSesion();
    }
    throw new ErrorDeApi(401, "sin_sesion", "La sesión no es válida o ya venció.");
  };

  cliente.use({
    async onRequest({ request }) {
      if (perdida) return perder();
      const url = new URL(request.url);
      if (url.origin !== location.origin || !url.pathname.startsWith("/api/v2/")) {
        throw new Error("La ruta solicitada no pertenece a la API de Tracker.");
      }
      const token = await obtenerToken();
      if (!token || perdida) return perder();
      request.headers.set("Authorization", `Bearer ${token}`);
      request.headers.set("Accept", "application/json");
    },
    async onResponse({ response }) {
      if (response.status === 401) return perder();
      if (response.ok) return;
      const cuerpo = (await response.json().catch(() => null)) as CuerpoDeError | null;
      const detalle = cuerpo?.error;
      const codigo = typeof detalle?.code === "string" ? detalle.code : "desconocido";
      const mensaje = typeof detalle?.message === "string" ? detalle.message : "";
      if (response.status === 503 && codigo === "solo_lectura") {
        alResponderSoloLectura?.();
      }
      throw new ErrorDeApi(response.status, codigo, mensaje);
    },
    onError() {
      return new ErrorDeApi(0, "sin_conexion", "No hubo respuesta de la API.");
    },
  });
  return cliente;
}
