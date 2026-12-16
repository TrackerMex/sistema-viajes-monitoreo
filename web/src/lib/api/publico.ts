// Cliente sin sesión del enlace público de seguimiento (19, R7–R10 y R18).
//
// Mientras la parte 1 publica el contrato de /api/v2/s/{token}, el tipo es
// local y copia R7; se cambia por el generado de tipos.ts cuando exista
// (reparto.md). Este módulo no importa Clerk ni el cliente con sesión: usa
// fetch a pelo, sin Bearer, con las credenciales del navegador fuera
// (`credentials: "omit"`).
/** Horarios de un tramo público: solo con `mostrar_horarios` (R7). */
export interface HorariosPublicos {
  salida_patio?: string | null;
  cita_carga?: string | null;
  salida_carga?: string | null;
  descarga_programada?: string | null;
  salida_patio_real?: string | null;
  cita_carga_real?: string | null;
  salida_carga_real?: string | null;
  descarga_real?: string | null;
  requiere_regreso_origen: boolean;
  regreso_origen_programado?: string | null;
  diferencia_descarga_minutos?: number | null;
}

/** Un tramo del viaje público, ya filtrado por permisos en la API (R7). */
export interface TramoPublico {
  tramo_numero: number;
  ruta?: string | null;
  origen?: string | null;
  lugar_carga?: string | null;
  destino?: string | null;
  /** Ausente por completo cuando el enlace no tiene `mostrar_horarios`. */
  horarios?: HorariosPublicos | null;
}

/** Lo que devuelve `GET /api/v2/s/{token}` (R7): nada interno, nunca el id. */
export interface SeguimientoPublico {
  folio: string;
  economico: string;
  estado: string;
  con_retraso: boolean;
  /** Solo con `mostrar_operador`; nulo si el enlace no lo muestra. */
  operador?: string | null;
  tramos: TramoPublico[];
}

export type ResultadoPublico =
  | { estado: "cargando" }
  | { estado: "listo"; viaje: SeguimientoPublico }
  | { estado: "no_encontrado" }
  | { estado: "limite"; espera: number }
  | { estado: "error" };

/** Formato del token de los Términos de la spec: 32 bytes en base64url sin relleno. */
export const TOKEN_DE_ENLACE = /^[A-Za-z0-9_-]{43}$/;

export function rutaPublica(token: string): string {
  return `/api/v2/s/${encodeURIComponent(token)}`;
}

/** `Retry-After` en segundos; si falta o no es un número, un minuto (R9). */
export function esperaDeLimite(valor: string | null): number {
  const segundos = Number(valor);
  return Number.isFinite(segundos) && segundos > 0 ? Math.ceil(segundos) : 60;
}

function esSeguimiento(valor: unknown): valor is SeguimientoPublico {
  if (typeof valor !== "object" || valor === null) return false;
  const viaje = valor as Partial<SeguimientoPublico>;
  return typeof viaje.folio === "string" && Array.isArray(viaje.tramos);
}

/** Una lectura del enlace público. Nunca lanza por un estado HTTP: lo dice el resultado. */
export async function obtenerSeguimiento(
  token: string,
  signal?: AbortSignal,
): Promise<ResultadoPublico> {
  let respuesta: Response;
  try {
    respuesta = await fetch(rutaPublica(token), {
      credentials: "omit",
      headers: { Accept: "application/json" },
      ...(signal ? { signal } : {}),
    });
  } catch {
    return { estado: "error" };
  }
  if (respuesta.status === 404) return { estado: "no_encontrado" };
  if (respuesta.status === 429) {
    return { estado: "limite", espera: esperaDeLimite(respuesta.headers.get("Retry-After")) };
  }
  if (!respuesta.ok) return { estado: "error" };
  try {
    const viaje: unknown = await respuesta.json();
    return esSeguimiento(viaje) ? { estado: "listo", viaje } : { estado: "error" };
  } catch {
    return { estado: "error" };
  }
}
