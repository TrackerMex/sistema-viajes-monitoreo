// Cliente de /api/v2 (migracion-auth-roles, R27): pone el token de Clerk en
// cada petición y, ante un 401, cierra la sesión una sola vez. Cuando llegue
// openapi-fetch, esto será su middleware.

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

export type RutaDeApi = `/api/v2/${string}`;

export type ClienteApi = <T>(ruta: RutaDeApi, init?: RequestInit) => Promise<T>;

export interface OpcionesDelCliente {
  /** `getToken()` de Clerk. */
  obtenerToken: () => Promise<string | null>;
  /** Se llama una sola vez, con el primer 401 o sin token. */
  alPerderLaSesion: () => void | Promise<void>;
}

export function crearClienteApi({
  obtenerToken,
  alPerderLaSesion,
}: OpcionesDelCliente): ClienteApi {
  let perdida = false;

  const perder = async (): Promise<never> => {
    if (!perdida) {
      perdida = true;
      await alPerderLaSesion();
    }
    throw new ErrorDeApi(401, "sin_sesion", "La sesión no es válida o ya venció.");
  };

  return async function pedir<T>(ruta: RutaDeApi, init: RequestInit = {}): Promise<T> {
    // Tras un 401 no se vuelve a llamar a la API: nada de ciclos.
    if (perdida) return perder();
    const token = await obtenerToken();
    if (!token) return perder();

    const cabeceras = new Headers(init.headers);
    cabeceras.set("Authorization", `Bearer ${token}`);
    cabeceras.set("Accept", "application/json");
    let respuesta: Response;
    try {
      respuesta = await fetch(ruta, { ...init, headers: cabeceras });
    } catch {
      throw new ErrorDeApi(0, "sin_conexion", "No hubo respuesta de la API.");
    }
    if (respuesta.status === 401) return perder();
    if (!respuesta.ok) {
      const cuerpo = (await respuesta.json().catch(() => ({}))) as CuerpoDeError;
      const codigo = typeof cuerpo.error?.code === "string" ? cuerpo.error.code : "desconocido";
      const mensaje = typeof cuerpo.error?.message === "string" ? cuerpo.error.message : "";
      throw new ErrorDeApi(respuesta.status, codigo, mensaje);
    }
    return (await respuesta.json()) as T;
  };
}
