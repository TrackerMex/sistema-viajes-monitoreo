// La sesión de Tracker (migracion-auth-roles): GET /api/v2/auth/yo. El rol
// sale solo de aquí, nunca de Clerk (R28).
import { queryOptions, type QueryClient } from "@tanstack/react-query";
import { redirect } from "@tanstack/react-router";

import type { components } from "../api/tipos";
import { ErrorDeApi, type ClienteApi } from "./api";
import type { EstadoDeAuth } from "./estado";

export type Sesion = components["schemas"]["UsuarioDeSesion"];
export type Rol = Sesion["rol"];

export function esDeMonitoreo(rol: Rol): boolean {
  return rol === "admin" || rol === "monitorista";
}

/** La primera pantalla de cada rol (R28). */
export function inicioDe(rol: Rol): "/inicio" | "/mis-viajes" {
  return esDeMonitoreo(rol) ? "/inicio" : "/mis-viajes";
}

export function consultaDeSesion(api: ClienteApi) {
  return queryOptions({
    queryKey: ["sesion"],
    queryFn: async () => {
      const { data } = await api.GET("/api/v2/auth/yo");
      if (!data) throw new ErrorDeApi(500, "desconocido", "Faltan los datos de sesión.");
      return data.usuario;
    },
    retry: false,
    staleTime: 5 * 60_000,
  });
}

/**
 * Para el `beforeLoad` de las rutas con sesión: la sesión de la caché o de la
 * API. Un 401 ya cerró la sesión (cliente de la API): lleva a /entrar. Un 403
 * `sin_acceso` lleva a /sin-acceso (R30) y uno `doble_factor_requerido`, a
 * /doble-factor (R31).
 */
export async function cargarSesion(context: {
  queryClient: QueryClient;
  auth: EstadoDeAuth;
}): Promise<Sesion> {
  try {
    return await context.queryClient.ensureQueryData(consultaDeSesion(context.auth.api));
  } catch (error) {
    if (error instanceof ErrorDeApi && error.estado === 401) {
      throw redirect({ to: "/entrar", search: { aviso: "sesion_vencida" }, replace: true });
    }
    if (error instanceof ErrorDeApi && error.estado === 403 && error.codigo === "sin_acceso") {
      throw redirect({ to: "/sin-acceso", replace: true });
    }
    if (
      error instanceof ErrorDeApi &&
      error.estado === 403 &&
      error.codigo === "doble_factor_requerido"
    ) {
      throw redirect({ to: "/doble-factor", replace: true });
    }
    throw error;
  }
}
