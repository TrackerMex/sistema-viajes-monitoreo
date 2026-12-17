// R57, R61 y R62: cuerpos de los envíos de Planificar y matriz de corrección,
// con los tipos generados del contrato (`tipos.ts`, sin editarlo a mano).
import type { components } from "../../../lib/api/tipos";
import { aRfc3339, partesEnCdmx } from "../../../lib/dominio/fechas";
import type {
  DatosDeProgramacion,
  HorarioCapturado,
  TramoFormulario,
} from "../../../lib/dominio/programacion";

export type TramoDetalle = components["schemas"]["Tramo"];
export type ViajeDetalle = components["schemas"]["ViajeDetallado"];
export type TramoPayload = components["schemas"]["TramoNuevo"];

function rfc(horario: HorarioCapturado): string | null {
  return aRfc3339(horario.fecha, horario.hora);
}

/** El portón de envío ya comprobó que los cuatro horarios están completos. */
function rfcExigido(horario: HorarioCapturado): string {
  const valor = rfc(horario);
  if (!valor) throw new Error("Falta un horario completo.");
  return valor;
}

export function tramoAPayload(tramo: TramoFormulario): TramoPayload {
  const regreso =
    tramo.requiere_regreso_origen &&
    (tramo.regreso_origen.fecha.trim() !== "" || tramo.regreso_origen.hora.trim() !== "")
      ? rfc(tramo.regreso_origen)
      : null;
  return {
    ruta: tramo.ruta.trim(),
    origen: tramo.origen.trim(),
    lugar_carga: tramo.lugar_carga.trim(),
    destino: tramo.destino.trim(),
    instrucciones: tramo.instrucciones.trim(),
    salida_patio: rfcExigido(tramo.salida_patio),
    cita_carga: rfcExigido(tramo.cita_carga),
    salida_carga: rfcExigido(tramo.salida_carga),
    descarga_programada: rfcExigido(tramo.descarga),
    requiere_regreso_origen: tramo.requiere_regreso_origen,
    regreso_origen_programado: regreso,
  };
}

export function cuerpoCrear(datos: DatosDeProgramacion): components["schemas"]["ViajeNuevo"] {
  return {
    cliente_id: Number(datos.cliente_id),
    folio: datos.folio.trim(),
    unidad_id: Number(datos.unidad_id),
    operador_id: Number(datos.operador_id),
    tramos: datos.tramos.map(tramoAPayload),
  };
}

function horarioDesdeDetalle(valor?: string | null): HorarioCapturado {
  if (!valor) return { fecha: "", hora: "" };
  return partesEnCdmx(valor);
}

function tramoDesdeDetalle(tramo: TramoDetalle): TramoFormulario {
  return {
    ruta: tramo.ruta ?? "",
    origen: tramo.origen ?? "",
    lugar_carga: tramo.lugar_carga ?? "",
    destino: tramo.destino ?? "",
    instrucciones: tramo.instrucciones ?? "",
    requiere_regreso_origen: tramo.requiere_regreso_origen ?? false,
    regreso_origen: horarioDesdeDetalle(tramo.regreso_origen_programado),
    salida_patio: horarioDesdeDetalle(tramo.salida_patio),
    cita_carga: horarioDesdeDetalle(tramo.cita_carga),
    salida_carga: horarioDesdeDetalle(tramo.salida_carga),
    descarga: horarioDesdeDetalle(tramo.descarga_programada),
  };
}

/**
 * Valores iniciales desde un viaje existente (duplicar, agregar o corregir).
 * El detalle no trae `operador_id`: el operador se resuelve desde la unidad
 * asignada en el formulario (R61).
 */
export function datosDesdeViaje(
  viaje: ViajeDetalle,
  opciones: { folio?: string } = {},
): DatosDeProgramacion {
  return {
    cliente_id: viaje.cliente_id,
    folio: opciones.folio ?? "",
    fecha_inicio: viaje.fecha_inicio.slice(0, 10),
    unidad_id: viaje.unidad_id,
    operador_id: "",
    tramos: [...(viaje.tramos ?? [])]
      .sort((a, b) => a.tramo_numero - b.tramo_numero)
      .map(tramoDesdeDetalle),
  };
}

export type CausaDeNoCorreccion = "terminado" | "sin_despacho" | "otro_dia";

export interface MatrizDeCorreccion {
  editable: boolean;
  causa: CausaDeNoCorreccion | null;
  texto: string | null;
}

/** R26/R62: editable si está abierto, tiene despacho vinculado y se capturó hoy. */
export function matrizDeCorreccion(
  tramo: Pick<TramoDetalle, "estado" | "dia_captura">,
  hoy: string,
): MatrizDeCorreccion {
  if (tramo.estado === "completado" || tramo.estado === "cancelado")
    return { editable: false, causa: "terminado", texto: "Terminado o cancelado" };
  if (!tramo.dia_captura)
    return {
      editable: false,
      causa: "sin_despacho",
      texto: "Sin despacho vinculado: avísale a monitoreo",
    };
  if (tramo.dia_captura.slice(0, 10) !== hoy)
    return {
      editable: false,
      causa: "otro_dia",
      texto: "Capturado otro día: pide una solicitud de edición",
    };
  return { editable: true, causa: null, texto: null };
}

const CAMPOS_DE_TEXTO = ["ruta", "origen", "lugar_carga", "destino", "instrucciones"] as const;
const CAMPOS_DE_HORARIO_PAYLOAD = [
  "salida_patio",
  "cita_carga",
  "salida_carga",
  "descarga_programada",
  "regreso_origen_programado",
] as const;

function mismoInstante(a: string | null | undefined, b: string | null | undefined): boolean {
  if (!a && !b) return true;
  if (!a || !b) return false;
  return Date.parse(a) === Date.parse(b);
}

/**
 * R62: PATCH con solo lo que cambió respecto del viaje guardado. Compara
 * campo por campo con valores anulables: un tramo sin cambios nunca entra
 * en el cuerpo, aunque le falten horarios guardados (N1). Un horario que la
 * persona borró en un tramo editable sí va como cambio (a nulo), y la
 * validación del formulario lo marca junto a su campo antes de enviar.
 */
export function cuerpoCorregir(
  datos: DatosDeProgramacion,
  original: ViajeDetalle,
): components["schemas"]["CorreccionDeViaje"] {
  const cuerpo: components["schemas"]["CorreccionDeViaje"] = {};
  if (datos.folio.trim() !== original.folio.trim()) cuerpo.folio = datos.folio.trim();

  // En el orden del formulario (`datosDesdeViaje`): a un viaje le pueden faltar
  // números de tramo, así que el lugar no dice el número.
  const guardados = [...(original.tramos ?? [])].sort((a, b) => a.tramo_numero - b.tramo_numero);
  const cambios: components["schemas"]["TramoCorregido"][] = [];
  datos.tramos.forEach((tramo, indice) => {
    const guardado = guardados[indice];
    if (!guardado) return;
    const payload = {
      ruta: tramo.ruta.trim(),
      origen: tramo.origen.trim(),
      lugar_carga: tramo.lugar_carga.trim(),
      destino: tramo.destino.trim(),
      instrucciones: tramo.instrucciones.trim(),
      salida_patio: rfc(tramo.salida_patio),
      cita_carga: rfc(tramo.cita_carga),
      salida_carga: rfc(tramo.salida_carga),
      descarga_programada: rfc(tramo.descarga),
      regreso_origen_programado:
        tramo.requiere_regreso_origen &&
        (tramo.regreso_origen.fecha.trim() !== "" || tramo.regreso_origen.hora.trim() !== "")
          ? rfc(tramo.regreso_origen)
          : null,
    };
    const cambiosDelTramo: Record<string, unknown> = { id: guardado.id };
    for (const campo of CAMPOS_DE_TEXTO) {
      const valor = payload[campo];
      if (valor !== (guardado[campo] ?? "").trim()) cambiosDelTramo[campo] = valor ?? null;
    }
    for (const campo of CAMPOS_DE_HORARIO_PAYLOAD) {
      if (!mismoInstante(payload[campo], guardado[campo])) cambiosDelTramo[campo] = payload[campo];
    }
    const requiere = tramo.requiere_regreso_origen;
    if (requiere !== (guardado.requiere_regreso_origen ?? false))
      cambiosDelTramo.requiere_regreso_origen = requiere;
    if (Object.keys(cambiosDelTramo).length > 1)
      cambios.push(cambiosDelTramo as components["schemas"]["TramoCorregido"]);
  });
  if (cambios.length > 0) cuerpo.tramos = cambios;
  return cuerpo;
}
