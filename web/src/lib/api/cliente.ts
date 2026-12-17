// migracion-lectura-viajes, R28. Una instancia por sesión de Clerk.
import createClient from "openapi-fetch";

import type { paths } from "./tipos";

/** Respuesta de error de la API: `{ error: { code, message } }`. */
interface CuerpoDeError {
  error?: { code?: unknown; message?: unknown; informe_id?: unknown; version?: unknown };
}

export class ErrorDeApi extends Error {
  /** Estado HTTP; 0 si no hubo respuesta (la red). */
  readonly estado: number;
  /** `error.code` de la API, o `sin_conexion` / `sin_sesion` / `desconocido`. */
  readonly codigo: string;
  /** Copia de informe vigente en un 409 de duplicada (R22, cruce 10). */
  readonly informe_id: number | undefined;
  /** Versión vigente de esa copia, para el `If-Match` del reemplazo. */
  readonly version: string | undefined;

  constructor(
    estado: number,
    codigo: string,
    mensaje: string,
    informeId?: number,
    version?: string,
  ) {
    super(mensaje);
    this.name = "ErrorDeApi";
    this.estado = estado;
    this.codigo = codigo;
    this.informe_id = informeId;
    this.version = version;
  }
}

export interface OpcionesDelCliente {
  /** `getToken()` de Clerk. */
  obtenerToken: () => Promise<string | null>;
  /** Se llama una sola vez, con el primer 401 o sin token. */
  alPerderLaSesion: () => void | Promise<void>;
  /** Se llama ante 503 `solo_lectura` para refrescar la fase de inmediato (R24). */
  alResponderSoloLectura?: () => void;
  /** Una respuesta 403 de sesión en cualquier consulta protegida retira la vista. */
  alRevocarAcceso?: (codigo: "sin_acceso" | "doble_factor_requerido") => void;
}

export function crearCliente({
  obtenerToken,
  alPerderLaSesion,
  alResponderSoloLectura,
  alRevocarAcceso,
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
    async onResponse({ request, response }) {
      if (response.status === 401) return perder();
      if (response.ok) return;
      const cuerpo = (await response.json().catch(() => null)) as CuerpoDeError | null;
      const detalle = cuerpo?.error;
      const codigo = typeof detalle?.code === "string" ? detalle.code : "desconocido";
      const mensaje = typeof detalle?.message === "string" ? detalle.message : "";
      // La guarda procesa los errores de /auth/yo. Las demás rutas también
      // pueden detectar una revocación antes del siguiente sondeo de fase.
      if (response.status === 403 && !request.signal.aborted) {
        const ruta = new URL(request.url).pathname;
        if (ruta !== "/api/v2/auth/yo") {
          if (codigo === "doble_factor_requerido") alRevocarAcceso?.(codigo);
          else if (codigo === "sin_acceso" || ruta === "/api/v2/fase")
            alRevocarAcceso?.("sin_acceso");
        }
      }
      if (response.status === 503 && codigo === "solo_lectura") {
        alResponderSoloLectura?.();
      }
      throw new ErrorDeApi(
        response.status,
        codigo,
        mensaje,
        typeof detalle?.informe_id === "number" ? detalle.informe_id : undefined,
        typeof detalle?.version === "string" ? detalle.version : undefined,
      );
    },
    onError() {
      return new ErrorDeApi(0, "sin_conexion", "No hubo respuesta de la API.");
    },
  });
  return cliente;
}
