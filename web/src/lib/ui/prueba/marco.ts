// Ayudas compartidas para las pruebas de pantallas que montan MarcoApp / MarcoDeUsuario.
import { respuestas, rutasPedidas } from "../../auth/prueba/entorno";

export const RUTA_FASE = "/api/v2/fase";
export const RUTA_CONTADOR_INCIDENCIAS = "/api/v2/incidencias?origen=viaje&limite=1";
export const RUTA_PLANIFICACIONES = "/api/v2/notificaciones/planificaciones";
export const RUTA_MENSAJES = "/api/v2/notificaciones/mensajes";

export function responderPlanificacionesVacias(solo_lectura = true) {
  respuestas.set(RUTA_PLANIFICACIONES, {
    estado: 200,
    cuerpo: { notificaciones: [], no_leidas: 0, solo_lectura },
  });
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
      ruta !== RUTA_MENSAJES,
  );
}
