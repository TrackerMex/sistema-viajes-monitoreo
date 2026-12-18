// Ayudas compartidas para las pruebas de pantallas que montan MarcoApp / MarcoDeUsuario.
import { respuestas, rutasPedidas } from "../../auth/prueba/entorno";

export const RUTA_FASE = "/api/v2/fase";
export const RUTA_CONTADOR_INCIDENCIAS = "/api/v2/incidencias?origen=viaje&limite=1";
export const RUTA_PLANIFICACIONES = "/api/v2/notificaciones/planificaciones";
export const RUTA_MENSAJES = "/api/v2/notificaciones/mensajes";
export const RUTA_EVENTOS = "/api/v2/eventos";
// Motor de reglas (18): el panel pide las pendientes y el resumen de los
// viajes visibles; ambas rutas entran en las listas exactas de peticiones.
export const RUTA_ACCIONES_PENDIENTES = "/api/v2/acciones?estado=pendiente&limite=50&pagina=1";
export const rutaResumenAlertas = (ids: number[]) =>
  `/api/v2/alertas/resumen?viajes=${[...ids].sort((a, b) => a - b).join(",")}`;

export function responderPlanificacionesVacias(solo_lectura = true) {
  respuestas.set(RUTA_PLANIFICACIONES, {
    estado: 200,
    cuerpo: { notificaciones: [], no_leidas: 0, solo_lectura },
  });
}

/** Sin acciones pendientes y sin alertas activas para los viajes dados. */
export function responderMotorVacio(idsDeViajes: number[] = []) {
  respuestas.set(RUTA_ACCIONES_PENDIENTES, {
    estado: 200,
    cuerpo: { acciones: [], total: 0 },
  });
  if (idsDeViajes.length > 0) {
    respuestas.set(rutaResumenAlertas(idsDeViajes), { estado: 200, cuerpo: {} });
  }
}

export function responderMensajesVacios(solo_lectura = true) {
  respuestas.set(RUTA_MENSAJES, {
    estado: 200,
    cuerpo: { conversaciones: [], no_leidos: 0, solo_lectura },
  });
}

export function rutasSinMarco(): string[] {
  return rutasPedidas().filter(
    (ruta) =>
      ruta !== RUTA_FASE &&
      ruta !== RUTA_CONTADOR_INCIDENCIAS &&
      ruta !== RUTA_PLANIFICACIONES &&
      ruta !== RUTA_MENSAJES &&
      ruta !== RUTA_EVENTOS,
  );
}
