// Dominio de la bitácora de eventos (pantalla-bitacora, R4, R8, R13).
// Reutilizado por BitacoraViaje y BitacoraGeneral para que las etiquetas de
// acciones y el formato de cambios antes→después vivan en un solo lugar.
import type { components } from "../api/tipos";
import { formatearFechaHora } from "./fechas";

export type EventoBitacora = components["schemas"]["EventoBitacora"];
export type FacetasBitacora = components["schemas"]["FacetasBitacora"];
export type PaginaBitacora = components["schemas"]["PaginaBitacora"];

const ETIQUETAS_ACCION: Record<string, string> = {
  // Operación de viajes y monitoreo
  nota_agregada: "Nota agregada",
  seguimiento: "Seguimiento",
  gps: "GPS actualizado",
  estado_viaje: "Estado del viaje",
  estado_tramo: "Estado del tramo",
  uso_ruta: "Uso de ruta",
  reapertura: "Reapertura de viaje",
  registrar_incidencia: "Incidencia registrada",
  estado_incidencia: "Estado de incidencia",
  anular_incidencia: "Incidencia anulada",
  enviar_papelera: "Enviado a papelera",
  restaurar: "Restaurado de papelera",
  // Solicitudes y correcciones de programación
  solicitud_creada: "Solicitud creada",
  solicitud_pendiente: "Solicitud pendiente",
  solicitud_en_revision: "Solicitud en revisión",
  solicitud_aplicada: "Solicitud aplicada",
  solicitud_rechazada: "Solicitud rechazada",
  solicitud_cancelada: "Solicitud cancelada",
  programacion_corregida: "Programación corregida",
  folio_corregido: "Folio corregido",
  // Administración
  cliente_creado: "Cliente creado",
  cliente_renombrado: "Cliente renombrado",
  cliente_desactivado: "Cliente desactivado",
  cliente_reactivado: "Cliente reactivado",
  usuario_creado: "Usuario creado",
  usuario_renombrado: "Usuario renombrado",
  rol_cambiado: "Rol cambiado",
  clientes_asignados: "Clientes asignados",
  usuario_desactivado: "Usuario desactivado",
  usuario_reactivado: "Usuario reactivado",
  usuario_vinculado: "Usuario vinculado",
  correo_cambiado: "Correo cambiado",
};

const ETIQUETAS_CAMPO: Record<string, string> = {
  descripcion: "Descripción",
  ubicacion: "Ubicación",
  gps_estado: "Estado GPS",
  gps_timestamp: "Hora GPS",
  gps_ubicacion: "Ubicación GPS",
  tramo_numero: "Número de tramo",
  operador_monitoreo: "Monitorista",
  regreso_origen_programado: "Regreso a origen programado",
  regreso_origen_real: "Regreso a origen real",
  vacio_real: "Vacío real",
};

function esRegistro(valor: unknown): valor is Record<string, unknown> {
  return typeof valor === "object" && valor !== null && !Array.isArray(valor);
}

export function textoLegible(clave: string): string {
  const limpia = clave.replace(/_/g, " ").trim();
  if (!limpia) return "Evento";
  return limpia.charAt(0).toUpperCase() + limpia.slice(1);
}

/** Convierte un código de `accion` en etiqueta legible en español; nunca falla con desconocidas. */
export function etiquetaDeAccion(accion: string): string {
  const conocida = ETIQUETAS_ACCION[accion];
  if (conocida) return conocida;
  return textoLegible(accion);
}

function etiquetaDeCampo(clave: string): string {
  return ETIQUETAS_CAMPO[clave] ?? textoLegible(clave);
}

export function textoValor(valor: unknown): string {
  if (valor === null || valor === undefined) return "—";
  if (typeof valor === "boolean") return valor ? "Sí" : "No";
  if (typeof valor === "string") {
    if (/^\d{4}-\d{2}-\d{2}T/.test(valor)) {
      try {
        return formatearFechaHora(valor);
      } catch {
        return valor;
      }
    }
    return valor;
  }
  if (typeof valor === "number" || typeof valor === "bigint") return String(valor);
  try {
    return JSON.stringify(valor);
  } catch {
    return String(valor);
  }
}

export interface EventoCambios {
  accion: string;
  antes?: unknown;
  despues?: unknown;
  motivo?: string | null;
}

/** Texto publicado de una nota: el evento lleva `{ texto }` en `despues`. */
export function textoDeNota(evento: Pick<EventoCambios, "accion" | "despues">): string | undefined {
  if (evento.accion !== "nota_agregada" || !esRegistro(evento.despues)) return undefined;
  const texto = evento.despues.texto;
  return typeof texto === "string" && texto.trim() ? texto : undefined;
}

/** Líneas «Campo: antes → después» de un evento; la nota se muestra aparte. */
export function cambiosDeEvento(evento: EventoCambios): string[] {
  if (textoDeNota(evento) !== undefined) return [];
  const { antes, despues } = evento;
  if (esRegistro(antes) || esRegistro(despues)) {
    const claves = [
      ...new Set([
        ...Object.keys(esRegistro(antes) ? antes : {}),
        ...Object.keys(esRegistro(despues) ? despues : {}),
      ]),
    ];
    return claves
      .filter(
        (clave) =>
          JSON.stringify(esRegistro(antes) ? antes[clave] : undefined) !==
          JSON.stringify(esRegistro(despues) ? despues[clave] : undefined),
      )
      .map(
        (clave) =>
          `${etiquetaDeCampo(clave)}: ${textoValor(esRegistro(antes) ? antes[clave] : undefined)} → ${textoValor(esRegistro(despues) ? despues[clave] : undefined)}`,
      );
  }
  if (despues !== undefined && despues !== null) return [`Después: ${textoValor(despues)}`];
  return [];
}

/** Resumen completo de un evento para mostrar en tabla o lista. */
export function resumenDeCambios(evento: EventoCambios): {
  nota?: string | undefined;
  cambios: string[];
  motivo?: string | undefined;
} {
  const nota = textoDeNota(evento);
  const cambios = cambiosDeEvento(evento);
  const motivo = evento.motivo?.trim() ? evento.motivo.trim() : undefined;
  return { nota, cambios, motivo };
}
