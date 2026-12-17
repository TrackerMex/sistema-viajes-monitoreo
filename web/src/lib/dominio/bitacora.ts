// Dominio de la bitácora de eventos (pantalla-bitacora, R4, R8, R13).
// Reutilizado por BitacoraViaje y BitacoraGeneral para que las etiquetas de
// acciones y el formato de cambios antes→después vivan en un solo lugar.
import type { components } from "../api/tipos";
import { textoRol, type RolEfectivo } from "./administracion";
import { ETIQUETAS_ESTADO_INCIDENCIA } from "./estados";
import { formatearFechaHora } from "./fechas";
import { CLAVES_GPS, esJsonGpsReconocido, gpsDe, type EstadoGps } from "./gpsManual";

export type EventoBitacora = components["schemas"]["EventoBitacora"];
export type FacetasBitacora = components["schemas"]["FacetasBitacora"];
export type PaginaBitacora = components["schemas"]["PaginaBitacora"];

export const ETIQUETAS_ACCION: Record<string, string> = {
  // Operación de viajes y monitoreo
  nota_agregada: "Nota agregada",
  seguimiento: "Seguimiento",
  gps: "GPS actualizado",
  ubicacion_actualizada: "Ubicación actualizada",
  estado_viaje: "Estado del viaje",
  estado_tramo: "Estado del tramo",
  uso_ruta: "Uso de ruta",
  reapertura: "Reapertura de viaje",
  registrar_incidencia: "Incidencia registrada",
  estado_incidencia: "Estado de incidencia",
  anular_incidencia: "Incidencia anulada",
  enviar_papelera: "Enviado a papelera",
  restaurar: "Restaurado de papelera",
  // Enlace público de seguimiento (enlace-publico-seguimiento, unión 19)
  enlace_creado: "Enlace creado",
  enlace_actualizado: "Enlace actualizado",
  enlace_revocado: "Enlace revocado",
  // Solicitudes y correcciones de programación
  solicitud_creada: "Solicitud creada",
  solicitud_pendiente: "Solicitud pendiente",
  solicitud_en_revision: "Solicitud en revisión",
  solicitud_aplicada: "Solicitud aplicada",
  solicitud_rechazada: "Solicitud rechazada",
  solicitud_cancelada: "Solicitud cancelada",
  programacion_corregida: "Programación corregida",
  folio_corregido: "Folio corregido",
  // Portal del cliente (migracion-portal-cliente): lo programado, sus
  // despachos, sus catálogos y las rutas del catálogo.
  viaje_creado: "Viaje creado",
  viaje_corregido: "Viaje corregido",
  tramo_creado: "Tramo creado",
  tramo_corregido: "Tramo corregido",
  despacho_creado: "Despacho creado",
  despacho_corregido: "Despacho corregido",
  unidad_creada: "Unidad creada",
  unidad_reactivada: "Unidad reactivada",
  unidad_cambiada: "Unidad cambiada",
  operador_creado: "Operador creado",
  operador_cambiado: "Operador cambiado",
  operador_baja: "Operador dado de baja",
  contacto_creado: "Contacto creado",
  contacto_cambiado: "Contacto cambiado",
  contacto_baja: "Contacto dado de baja",
  ruta_agregada: "Ruta agregada",
  ruta_cambiada: "Ruta cambiada",
  ruta_oculta: "Ruta oculta",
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
  // Importar e informes (migracion-importar-informes, 0017 y sus casos)
  plantilla_creada: "Plantilla creada",
  plantilla_cambiada: "Plantilla cambiada",
  plantilla_reactivada: "Plantilla reactivada",
  lote_validado: "Lote validado",
  lote_importado: "Lote importado",
  informe_guardado: "Informe guardado",
  informe_reemplazado: "Informe reemplazado",
  informe_retirado: "Informe retirado",
  // Mensajes por viaje y aviso al operador (mensajes-viaje, R9)
  mensaje_enviado: "Mensaje enviado",
  aviso_operador_whatsapp: "Aviso al operador por WhatsApp",
};

const ETIQUETAS_ENTIDAD: Record<string, string> = {
  mensaje: "Mensaje",
  aviso_operador: "Aviso al operador",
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
  cita_carga: "Cita de carga",
  cita_carga_real: "Cita de carga real",
  salida_patio: "Salida de patio",
  salida_patio_real: "Salida de patio real",
  salida_patio_programada: "Salida de patio programada",
  salida_carga: "Salida de carga",
  salida_carga_real: "Salida de carga real",
  salida_carga_programada: "Salida de carga programada",
  descarga: "Descarga",
  descarga_real: "Descarga real",
  descarga_programada: "Descarga programada",
  estado_previo: "Estado previo",
  en_papelera: "En papelera",
  veces_usada: "Veces usada",
  ultima_vez_usada: "Última vez usada",
  campos_cambiados: "Campos cambiados",
  fecha_inicio: "Fecha de inicio",
  fecha_fin: "Fecha de fin",
  lugar_carga: "Lugar de carga",
  direccion: "Dirección",
  telefonos: "Teléfonos",
  correos: "Correos",
  // Portal del cliente: campos de lo programado y de sus catálogos.
  ruta: "Ruta",
  origen: "Origen",
  destino: "Destino",
  instrucciones: "Instrucciones",
  requiere_regreso_origen: "Requiere regreso a origen",
  fecha_programada: "Fecha programada",
  folio: "Folio",
  economico: "Económico",
  placas: "Placas",
  equipos: "Equipos",
  operador: "Operador",
  activo: "Activo",
  nombre: "Nombre",
  cargo: "Cargo",
  area: "Área",
  prioridad: "Prioridad",
  acciones: "Acciones",
  observaciones: "Observaciones",
  etiqueta: "Etiqueta",
  // Enlace público (unión 19): los nombres del diálogo de compartir
  mostrar_mapa: "Mapa de la ruta",
  mostrar_horarios: "Horarios programados y reales",
  mostrar_operador: "Nombre del operador",
  vence_el: "Vencimiento",
};

/** Códigos de estado que guardan los eventos, con la etiqueta del dominio web. */
const ETIQUETAS_DE_VALOR_ESTADO: Record<string, string> = {
  planificado: "Programado",
  pendiente: "Pendiente",
  en_curso: "En curso",
  completado: "Completado",
  cancelado: "Cancelado",
  cancelada: "Cancelada",
  aplicada: "Aplicada",
  rechazada: "Rechazada",
  en_revision: "En revisión",
  // Estados de incidencia (0009): los textos viven en dominio/estados.
  ...ETIQUETAS_ESTADO_INCIDENCIA,
};

const ETIQUETAS_ORIGEN: Record<string, string> = {
  pendiente: "Pendiente",
  decision: "Decisión",
  legacy: "Heredado",
  nativo: "Nativo",
  viaje: "Viaje",
  seguimiento: "Seguimiento",
  monitoreo: "Monitoreo",
  cliente: "Cliente",
  regla: "Aviso de monitoreo",
};

const ETIQUETAS_SEVERIDAD: Record<string, string> = {
  alta: "Alta",
  media: "Media",
  baja: "Baja",
};

const ETIQUETAS_GPS: Record<EstadoGps, string> = {
  pending: "Pendiente",
  ok: "Validado",
  na: "No aplica",
};

const ROLES_CONOCIDOS = new Set<string>([
  "admin",
  "monitorista",
  "cliente_editor",
  "cliente_lector",
]);

const CAMPOS_DE_ESTADO = new Set(["estado", "estado_previo", "estado_anterior"]);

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

/** Convierte un código de `entidad` en etiqueta legible en español; tolera desconocidas. */
export function etiquetaDeEntidad(entidad: string): string {
  return ETIQUETAS_ENTIDAD[entidad] ?? textoLegible(entidad);
}

/** Autor visible del evento: persona si existe; si no, la regla proponente. */
export function autorDeEvento(evento: {
  actor_nombre?: string | null | undefined;
  regla_proponente?: string | null | undefined;
}): string {
  const persona = evento.actor_nombre?.trim();
  if (persona) return persona;
  const regla = evento.regla_proponente?.trim();
  if (regla) return regla;
  return "Sistema";
}

function etiquetaDeCampo(clave: string): string {
  return ETIQUETAS_CAMPO[clave] ?? textoLegible(clave);
}

const CAMPOS_OCULTOS = new Set([
  "token",
  "token_hash",
  "url",
  "cuerpo",
  "wa_me_url",
  "url_whatsapp",
  "telefono",
]);
const CAMPOS_PRIVADOS_MENSAJE = new Set(["mensaje", "texto", "telefonos"]);

function esIdInterno(clave: string): boolean {
  // Token, huella y URL del enlace público nunca se muestran (unión 19, R12):
  // la API ya no los guarda en el evento, pero la pantalla no los repetiría
  // aunque un detalle cargado los trajera.
  return (
    clave === "id" ||
    clave === "despachos" ||
    clave === "tramo_activado" ||
    CAMPOS_OCULTOS.has(clave) ||
    clave.endsWith("_id")
  );
}

function textoDeLista(lista: unknown[]): string {
  // Una lista de ids se lee como cantidad («Clientes: 1 → 2»); una de textos, con comas.
  if (lista.every((item) => typeof item === "number")) return String(lista.length);
  return lista.map((item) => textoValor(item)).join(", ");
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
  if (Array.isArray(valor)) return valor.length ? textoDeLista(valor) : "—";
  if (esRegistro(valor)) {
    // Nunca JSON: los valores de un objeto desconocido se unen legibles.
    const partes = Object.entries(valor)
      .filter(([clave]) => !esIdInterno(clave))
      .map(([, item]) => textoValor(item))
      .filter((texto) => texto !== "—");
    return partes.length ? partes.join(", ") : "—";
  }
  return String(valor);
}

interface HojaDeEvento {
  clave: string;
  valor: unknown;
}

/** Hojas en orden de aparición, con claves repetidas si vienen de objetos distintos. */
function aplanar(valor: unknown): HojaDeEvento[] {
  const salida: HojaDeEvento[] = [];
  const recorrer = (actual: unknown): void => {
    if (!esRegistro(actual)) return;
    for (const [clave, item] of Object.entries(actual)) {
      if (esIdInterno(clave)) continue;
      if (esRegistro(item)) recorrer(item);
      else salida.push({ clave, valor: item });
    }
  };
  recorrer(valor);
  return salida;
}

function agrupar(hojas: HojaDeEvento[]): Map<string, unknown[]> {
  const grupos = new Map<string, unknown[]>();
  for (const { clave, valor } of hojas) {
    const lista = grupos.get(clave) ?? [];
    lista.push(valor);
    grupos.set(clave, lista);
  }
  return grupos;
}

/** El texto de un lado de la línea, según el campo (estados y reservados con etiqueta). */
function textoDeLado(clave: string, valor: unknown): string {
  if (clave === "campos_cambiados" && Array.isArray(valor)) {
    return valor.map((item) => etiquetaDeCampo(String(item))).join(", ");
  }
  if (CAMPOS_DE_ESTADO.has(clave) && typeof valor === "string") {
    return ETIQUETAS_DE_VALOR_ESTADO[valor] ?? valor;
  }
  if (clave === "rol" && typeof valor === "string") {
    return ROLES_CONOCIDOS.has(valor) ? textoRol(valor as RolEfectivo) : valor;
  }
  if (clave === "origen" && typeof valor === "string") {
    return ETIQUETAS_ORIGEN[valor] ?? valor;
  }
  if (clave === "severidad" && typeof valor === "string") {
    return ETIQUETAS_SEVERIDAD[valor] ?? valor;
  }
  return textoValor(valor);
}

type GpsInterpretado =
  | { tipo: "vacio" }
  | { tipo: "libre"; texto: string }
  | { tipo: "mapa"; mapa: Record<string, EstadoGps> }
  | { tipo: "no_reconocido" };

function interpretarGpsEstado(valor: unknown): GpsInterpretado {
  if (valor === null || valor === undefined) return { tipo: "vacio" };
  if (typeof valor !== "string") return { tipo: "no_reconocido" };
  const crudo = valor.trim();
  if (!crudo) return { tipo: "vacio" };
  if (crudo.startsWith("{") || crudo.startsWith("[")) {
    try {
      JSON.parse(crudo);
    } catch {
      return { tipo: "libre", texto: crudo };
    }
    if (!esJsonGpsReconocido(crudo)) return { tipo: "no_reconocido" };
    return { tipo: "mapa", mapa: gpsDe({ gps_estado: crudo }) };
  }
  return { tipo: "libre", texto: crudo };
}

function lineasDeGps(valorAntes: unknown, valorDespues: unknown): string[] {
  const a = interpretarGpsEstado(valorAntes);
  const d = interpretarGpsEstado(valorDespues);
  if (a.tipo === "no_reconocido" || d.tipo === "no_reconocido") {
    return ["Estado GPS: Formato no reconocido"];
  }
  if ((a.tipo === "mapa" || a.tipo === "vacio") && (d.tipo === "mapa" || d.tipo === "vacio")) {
    const lineas: string[] = [];
    for (const { clave, etiqueta } of CLAVES_GPS) {
      const estAntes = a.tipo === "mapa" ? a.mapa[clave] : undefined;
      const estDespues = d.tipo === "mapa" ? d.mapa[clave] : undefined;
      if (estAntes === estDespues) continue;
      const tAntes = estAntes ? ETIQUETAS_GPS[estAntes] : "—";
      const tDespues = estDespues ? ETIQUETAS_GPS[estDespues] : "—";
      lineas.push(`${etiqueta}: ${tAntes} → ${tDespues}`);
    }
    return lineas;
  }
  const ladoA = a.tipo === "libre" ? a.texto : a.tipo === "mapa" ? "Validación anterior" : "—";
  const ladoD = d.tipo === "libre" ? d.texto : d.tipo === "mapa" ? "Validación actualizada" : "—";
  if (ladoA === ladoD) return [];
  return [`Estado GPS: ${ladoA} → ${ladoD}`];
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
    const antesPorClave = agrupar(aplanar(antes));
    const despuesPorClave = agrupar(aplanar(despues));
    const claves = [...new Set([...antesPorClave.keys(), ...despuesPorClave.keys()])];
    const lineas: string[] = [];
    for (const clave of claves) {
      if (
        (evento.accion === "mensaje_enviado" || evento.accion === "aviso_operador_whatsapp") &&
        CAMPOS_PRIVADOS_MENSAJE.has(clave)
      ) {
        continue;
      }
      const listaAntes = antesPorClave.get(clave) ?? [];
      const listaDespues = despuesPorClave.get(clave) ?? [];
      const total = Math.max(listaAntes.length, listaDespues.length);
      for (let indice = 0; indice < total; indice += 1) {
        const valorAntes = listaAntes[indice];
        const valorDespues = listaDespues[indice];
        if (JSON.stringify(valorAntes) === JSON.stringify(valorDespues)) continue;
        if (clave === "estado" && esRegistro(antes) && valorAntes === undefined) continue;
        if (clave === "gps_estado") {
          lineas.push(...lineasDeGps(valorAntes, valorDespues));
          continue;
        }
        const esListaDeIds =
          Array.isArray(valorAntes) &&
          Array.isArray(valorDespues) &&
          valorAntes.every((item) => typeof item === "number") &&
          valorDespues.every((item) => typeof item === "number");
        const mismoTamano =
          esListaDeIds && (valorAntes as unknown[]).length === (valorDespues as unknown[]).length;
        const textoAntes = textoValor(valorAntes);
        const textoDespues = mismoTamano
          ? `${textoValor(valorDespues)} (con cambios)`
          : textoDeLado(clave, valorDespues);
        const antesSegunCampo = mismoTamano ? textoAntes : textoDeLado(clave, valorAntes);
        if (antesSegunCampo === "—" && textoDespues === "—") continue;
        lineas.push(`${etiquetaDeCampo(clave)}: ${antesSegunCampo} → ${textoDespues}`);
      }
    }
    return lineas;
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
