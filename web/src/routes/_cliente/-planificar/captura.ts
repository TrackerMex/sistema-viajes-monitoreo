// R53, R58 y R62: reglas puras de lo que la persona captura en Planificar. Qué
// fechas se mueven con la fecha de inicio y qué se conserva al llegar otra
// versión del viaje.
import {
  CAMPOS_DE_HORARIO,
  moverTramoDias,
  tramoVacio,
  type CampoDeHorario,
  type DatosDeProgramacion,
  type TramoFormulario,
} from "../../../lib/dominio/programacion";
import type { ModoPlanificar } from "./busqueda";
import { datosDesdeViaje, matrizDeCorreccion, type TramoDetalle, type ViajeDetalle } from "./envio";
import { textoDeHorario } from "./textos";

export type CampoConFecha = CampoDeHorario | "regreso_origen";

const CAMPOS_CON_FECHA: readonly CampoConFecha[] = [...CAMPOS_DE_HORARIO, "regreso_origen"];

/**
 * Mueve los días indicados cada fecha que la persona no cambió a mano (R53).
 * Las horas y los días entre un horario y otro quedan igual, también cuando un
 * tramo cruza la medianoche.
 */
export function moverFechasPropuestas(
  tramos: TramoFormulario[],
  dias: number,
  cambiadaAMano: (indice: number, campo: CampoConFecha) => boolean,
): TramoFormulario[] {
  return tramos.map((tramo, indice) => {
    const movido = moverTramoDias(tramo, dias);
    for (const campo of CAMPOS_CON_FECHA)
      if (cambiadaAMano(indice, campo)) movido[campo] = tramo[campo];
    return movido;
  });
}

/** Los tramos en el orden del formulario (el mismo de `datosDesdeViaje`). */
export function tramosOrdenados(viaje: ViajeDetalle | null): TramoDetalle[] {
  return [...(viaje?.tramos ?? [])].sort((a, b) => a.tramo_numero - b.tramo_numero);
}

/** Con qué empieza el formulario que parte de un viaje (R61, R62). */
export function datosDelViaje(
  modo: Exclude<ModoPlanificar, "crear">,
  viaje: ViajeDetalle,
  hoy: string,
): DatosDeProgramacion {
  const datos = datosDesdeViaje(viaje, { folio: modo === "duplicar" ? "" : viaje.folio });
  if (modo !== "agregar-tramo") return datos;
  const ultimaFecha = datos.tramos.at(-1)?.descarga.fecha || datos.fecha_inicio || hoy;
  return { ...datos, tramos: [...datos.tramos, tramoVacio(ultimaFecha)] };
}

const iguales = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);

const NOMBRES = {
  ruta: "ruta",
  origen: "origen",
  lugar_carga: "lugar de carga",
  destino: "destino",
  instrucciones: "instrucciones",
  salida_patio: "salida de patio",
  cita_carga: "cita de carga",
  salida_carga: "salida de carga",
  descarga: "descarga",
} as const;
const CAMPOS = Object.keys(NOMBRES) as Array<keyof typeof NOMBRES>;

/** La casilla y el horario del regreso son un solo dato: se conservan juntos. */
const regresoDe = ({ requiere_regreso_origen, regreso_origen }: TramoFormulario) => ({
  requiere_regreso_origen,
  regreso_origen,
});

/** Lo que la persona cambió se queda; lo demás toma el valor nuevo. */
function mezclarTramo(
  antes: TramoFormulario,
  capturado: TramoFormulario,
  nuevo: TramoFormulario,
): TramoFormulario {
  const cambiados = CAMPOS.filter((campo) => !iguales(capturado[campo], antes[campo]));
  return {
    ...nuevo,
    ...Object.fromEntries(cambiados.map((campo) => [campo, capturado[campo]])),
    ...(iguales(regresoDe(capturado), regresoDe(antes)) ? {} : regresoDe(capturado)),
  };
}

type Dato = keyof typeof NOMBRES | "regreso";

/** El valor de un dato como se guarda: los espacios de los lados no cuentan. */
function valorDe(tramo: TramoFormulario, dato: Dato) {
  const valor = dato === "regreso" ? regresoDe(tramo) : tramo[dato];
  return typeof valor === "string" ? valor.trim() : valor;
}

const distintos = (a: TramoFormulario, b: TramoFormulario): Dato[] =>
  [...CAMPOS, "regreso" as const].filter((dato) => !iguales(valorDe(a, dato), valorDe(b, dato)));

function describir(tramo: TramoFormulario, datos: Dato[]): string {
  return datos
    .map((dato) => {
      if (dato === "regreso")
        return tramo.requiere_regreso_origen
          ? `regreso a origen ${textoDeHorario(tramo.regreso_origen)}`
          : "sin regreso a origen";
      const valor = tramo[dato];
      if (typeof valor !== "string") return `${NOMBRES[dato]} ${textoDeHorario(valor)}`;
      return valor.trim() === "" ? `${NOMBRES[dato]} en blanco` : `${NOMBRES[dato]} «${valor}»`;
    })
    .join(", ");
}

/**
 * R9 y R58: de lo que cambió en los dos lados (`choques`), lo que el viaje
 * guardado todavía dice distinto a la captura, con el valor guardado.
 */
export function describirChoques(
  choques: ReadonlySet<string>,
  guardado: ViajeDetalle,
  capturado: DatosDeProgramacion,
): string[] {
  const { folio, tramos } = datosDesdeViaje(guardado, { folio: guardado.folio });
  const textos =
    choques.has("folio") && folio.trim() !== capturado.folio.trim() ? [`Folio «${folio}»`] : [];
  tramosOrdenados(guardado).forEach(({ id }, indice) => {
    const nuevo = tramos[indice];
    const mio = capturado.tramos[indice];
    if (!nuevo || !mio) return;
    const datos = distintos(mio, nuevo).filter((dato) => choques.has(`${id}:${dato}`));
    if (datos.length > 0) textos.push(`Tramo ${indice + 1}: ${describir(nuevo, datos)}`);
  });
  return textos;
}

export interface CapturaRefrescada {
  /** Lo guardado en la versión nueva: contra esto se sabe si hay cambios. */
  iniciales: DatosDeProgramacion;
  /** Lo que muestra el formulario: la versión nueva con lo que cambió la persona. */
  datos: DatosDeProgramacion;
  /** Cambios que la versión nueva ya no deja enviar, para decírselos. */
  perdidos: string[];
  /**
   * Lo que cambió la persona y también cambió en el viaje, con otro valor:
   * `folio` o `<id del tramo>:<dato>` (ver `describirChoques`).
   */
  choques: string[];
}

/**
 * R58: al llegar otra versión del viaje se refresca solo lo que la persona no
 * tocó. El tramo que está agregando queda completo. Una corrección en un tramo
 * que ya no se puede corregir no se enviaría: el tramo se ve como está guardado
 * y el cambio se nombra en `perdidos`. Lo que cambió en los dos lados se queda
 * como lo capturó la persona y se anota en `choques` (R9).
 */
export function refrescarCaptura({
  modo,
  hoy,
  anterior,
  nuevo,
  capturado,
}: {
  modo: "agregar-tramo" | "corregir";
  hoy: string;
  anterior: ViajeDetalle;
  nuevo: ViajeDetalle;
  capturado: DatosDeProgramacion;
}): CapturaRefrescada {
  const antes = datosDelViaje(modo, anterior, hoy);
  const iniciales = datosDelViaje(modo, nuevo, hoy);

  if (modo === "agregar-tramo") {
    const tramo = capturado.tramos.at(-1);
    if (!tramo || iguales(tramo, antes.tramos.at(-1)))
      return { iniciales, datos: iniciales, perdidos: [], choques: [] };
    const tramos = [...iniciales.tramos.slice(0, -1), tramo];
    return { iniciales, datos: { ...iniciales, tramos }, perdidos: [], choques: [] };
  }

  const perdidos: string[] = [];
  const choques: string[] = [];
  const guardados = tramosOrdenados(nuevo);
  const editables = guardados.map((tramo) => matrizDeCorreccion(tramo, hoy).editable);
  const tramos = [...iniciales.tramos];

  let folio = iniciales.folio;
  if (capturado.folio !== antes.folio) {
    if (editables.every(Boolean)) {
      folio = capturado.folio;
      if (iniciales.folio !== antes.folio) choques.push("folio");
    } else perdidos.push(`Folio «${capturado.folio}»`);
  }
  tramosOrdenados(anterior).forEach(({ id }, previo) => {
    const base = antes.tramos[previo];
    const tramo = capturado.tramos[previo];
    if (!base || !tramo) return;
    const indice = guardados.findIndex((guardado) => guardado.id === id);
    const actual = tramos[indice];
    if (actual && editables[indice]) {
      tramos[indice] = mezclarTramo(base, tramo, actual);
      const ajenos = distintos(base, actual);
      for (const dato of distintos(base, tramo))
        if (ajenos.includes(dato)) choques.push(`${id}:${dato}`);
      return;
    }
    const cambios = distintos(base, tramo);
    if (cambios.length > 0)
      perdidos.push(`Tramo ${(actual ? indice : previo) + 1}: ${describir(tramo, cambios)}`);
  });
  return { iniciales, datos: { ...iniciales, folio, tramos }, perdidos, choques };
}
