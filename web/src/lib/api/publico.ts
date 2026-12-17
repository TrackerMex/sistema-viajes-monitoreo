// Cliente sin sesión del enlace público de seguimiento (19, R7–R10 y R18).
//
// El contrato de la parte 1 ya está publicado (`contrato-listo.md`): los
// tipos son los generados de tipos.ts, con los nombres del dominio público.
// Este módulo no importa Clerk ni el cliente con sesión: usa fetch a pelo,
// sin Bearer, con las credenciales del navegador fuera (`credentials: "omit"`).
import type { components } from "./tipos";

/** Horarios de un tramo público: solo con `mostrar_horarios` (R7). */
export type HorariosPublicos = components["schemas"]["HorariosDelEnlace"];

/** Un tramo del viaje público, ya filtrado por permisos en la API (R7). */
export type TramoPublico = components["schemas"]["TramoDelEnlace"];

/** Lo que devuelve `GET /api/v2/s/{token}` (R7): nada interno, nunca el id. */
export type SeguimientoPublico = components["schemas"]["VistaDelEnlace"];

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
  // Un token con el formato equivocado dice lo mismo que un 404, sin tocar
  // la red (19, correccion-4/H3): el límite por IP no se gasta en basura.
  if (!TOKEN_DE_ENLACE.test(token)) return { estado: "no_encontrado" };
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
