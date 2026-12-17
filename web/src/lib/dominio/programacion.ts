// R12–R16, R52, R53 y R55: reglas de programación en la web (TanStack Form +
// Zod), espejo de `domain/horarios.rs` y de las restricciones de alta de la
// API. La pantalla captura fecha y hora por separado; aquí se comparan como
// texto `AAAA-MM-DDTHH:mm`, que ordena igual en días distintos y al cruzar
// medianoche. Los casos compartidos con Rust viven en
// `api/tests/fixtures/programacion/casos.json` (los crea la parte A).
import { z } from "zod";

import { aRfc3339, esFechaValida, esHoraValida, sumarDias } from "./fechas";

export interface HorarioCapturado {
  fecha: string;
  hora: string;
}

export interface TramoFormulario {
  ruta: string;
  origen: string;
  lugar_carga: string;
  destino: string;
  instrucciones: string;
  requiere_regreso_origen: boolean;
  regreso_origen: HorarioCapturado;
  salida_patio: HorarioCapturado;
  cita_carga: HorarioCapturado;
  salida_carga: HorarioCapturado;
  descarga: HorarioCapturado;
}

export interface DatosDeProgramacion {
  cliente_id: number | string;
  folio: string;
  fecha_inicio: string;
  unidad_id: number | string;
  operador_id: number | string;
  tramos: TramoFormulario[];
}

export interface ErrorDeProgramacion {
  /** Número de tramo (1 en adelante) o undefined para el viaje. */
  tramo?: number;
  campo: string;
  mensaje: string;
}

export type CampoGeneral = "cliente_id" | "folio" | "fecha_inicio" | "unidad_id" | "operador_id";

const CAMPOS_GENERALES: readonly CampoGeneral[] = [
  "cliente_id",
  "folio",
  "fecha_inicio",
  "unidad_id",
  "operador_id",
];

/**
 * Opciones de la única validación (R12–R16): la pantalla, el esquema de Zod y
 * el portón de envío comparten este mismo resultado.
 */
export interface OpcionesDeValidacion {
  /** Índices de tramo (0 en adelante) que se validan; el resto no (corregir). */
  indices?: ReadonlySet<number> | readonly number[] | undefined;
  /**
   * Vecinos no editables (no cancelados) que cuentan solo para encadenar (R14/R27):
   * la salida de un tramo validado se compara contra la descarga del vecino anterior.
   */
  vecinos?: readonly number[] | undefined;
  /** Campos generales que se validan; por omisión, todos. */
  camposGenerales?: readonly CampoGeneral[] | undefined;
  /**
   * Instante guardado de cada horario (RFC 3339), por índice de tramo. El que
   * no cambió no se revisa contra hoy (R16, corregir); el que falta se revisa.
   */
  instantesOriginales?:
    | ReadonlyArray<Partial<Record<CampoDeHorario | "regreso_origen", string | null | undefined>>>
    | undefined;
}

export const CAMPOS_DE_HORARIO = [
  "salida_patio",
  "cita_carga",
  "salida_carga",
  "descarga",
] as const;
export type CampoDeHorario = (typeof CAMPOS_DE_HORARIO)[number];

const ETIQUETAS_DE_HORARIO: Record<CampoDeHorario, { titulo: string; articulo: string }> = {
  salida_patio: { titulo: "La salida de patio", articulo: "la salida de patio" },
  cita_carga: { titulo: "La cita de carga", articulo: "la cita de carga" },
  salida_carga: { titulo: "La salida de carga", articulo: "la salida de carga" },
  descarga: { titulo: "La descarga", articulo: "la descarga" },
};

export interface HorarioVacio {
  fecha: string;
  hora: string;
}

export function horarioVacio(fecha = ""): HorarioVacio {
  return { fecha, hora: "" };
}

export function tramoVacio(fecha = ""): TramoFormulario {
  return {
    ruta: "",
    origen: "",
    lugar_carga: "",
    destino: "",
    instrucciones: "",
    requiere_regreso_origen: false,
    regreso_origen: { fecha: "", hora: "" },
    salida_patio: { fecha, hora: "" },
    cita_carga: { fecha, hora: "" },
    salida_carga: { fecha, hora: "" },
    descarga: { fecha, hora: "" },
  };
}

/** Un tramo con datos para las pruebas: orden estricto el 2026-12-16. */
export function tramoValidoParaPruebas(): TramoFormulario {
  return {
    ...tramoVacio("2026-12-16"),
    origen: "Patio León",
    destino: "Patio Querétaro",
    salida_patio: { fecha: "2026-12-16", hora: "08:40" },
    cita_carga: { fecha: "2026-12-16", hora: "09:00" },
    salida_carga: { fecha: "2026-12-16", hora: "10:00" },
    descarga: { fecha: "2026-12-16", hora: "18:00" },
  };
}

/** Mueve un horario capturado el mismo número de días (R61, duplicar). */
export function moverHorarioDias(horario: HorarioCapturado, dias: number): HorarioCapturado {
  if (!esFechaValida(horario.fecha)) return { ...horario };
  return { fecha: sumarDias(horario.fecha, dias), hora: horario.hora };
}

/** Mueve todos los horarios de un tramo el mismo número de días (R61). */
export function moverTramoDias(tramo: TramoFormulario, dias: number): TramoFormulario {
  return {
    ...tramo,
    salida_patio: moverHorarioDias(tramo.salida_patio, dias),
    cita_carga: moverHorarioDias(tramo.cita_carga, dias),
    salida_carga: moverHorarioDias(tramo.salida_carga, dias),
    descarga: moverHorarioDias(tramo.descarga, dias),
    regreso_origen: moverHorarioDias(tramo.regreso_origen, dias),
  };
}

function completo(horario: HorarioCapturado): boolean {
  return esFechaValida(horario.fecha) && esHoraValida(horario.hora);
}

/** ¿El horario capturado es el mismo instante que el guardado? (R16, corregir). */
function sinCambiar(
  opciones: OpcionesDeValidacion,
  indice: number,
  campo: CampoDeHorario | "regreso_origen",
  horario: HorarioCapturado,
): boolean {
  const original = opciones.instantesOriginales?.[indice]?.[campo];
  if (!original) return false;
  const actual = aRfc3339(horario.fecha, horario.hora);
  return actual !== null && Date.parse(actual) === Date.parse(original);
}

function vacio(horario: HorarioCapturado): boolean {
  return horario.fecha.trim() === "" && horario.hora.trim() === "";
}

/** Texto comparable `AAAA-MM-DDTHH:mm`; ordena entre días y medianoche. */
function instante(horario: HorarioCapturado): string {
  return `${horario.fecha}T${horario.hora.slice(0, 5)}`;
}

const sinId = (valor: number | string) => valor === "" || valor === 0 || valor == null;

function largo(texto: string, maximo: number): boolean {
  return texto.trim().length > maximo;
}

export function validarProgramacion(
  datos: DatosDeProgramacion,
  hoy: string,
  opciones: OpcionesDeValidacion = {},
): ErrorDeProgramacion[] {
  const errores: ErrorDeProgramacion[] = [];
  const generales = new Set(opciones.camposGenerales ?? CAMPOS_GENERALES);
  const indices = opciones.indices
    ? new Set(opciones.indices)
    : new Set(datos.tramos.map((_, i) => i));

  if (generales.has("cliente_id") && sinId(datos.cliente_id))
    errores.push({ campo: "cliente_id", mensaje: "Elige un cliente." });
  if (generales.has("folio")) {
    if (datos.folio.trim() === "") errores.push({ campo: "folio", mensaje: "Escribe el folio." });
    else if (largo(datos.folio, 100))
      errores.push({ campo: "folio", mensaje: "El folio no puede pasar de 100 caracteres." });
  }
  if (generales.has("fecha_inicio")) {
    if (!esFechaValida(datos.fecha_inicio))
      errores.push({ campo: "fecha_inicio", mensaje: "Elige la fecha de inicio." });
    else if (datos.fecha_inicio < hoy)
      errores.push({
        campo: "fecha_inicio",
        mensaje: "La fecha de inicio no puede ser anterior a hoy.",
      });
  }
  if (generales.has("unidad_id") && sinId(datos.unidad_id))
    errores.push({ campo: "unidad_id", mensaje: "Elige una unidad." });
  if (generales.has("operador_id") && sinId(datos.operador_id))
    errores.push({ campo: "operador_id", mensaje: "Elige un operador." });
  if (datos.tramos.length < 1)
    errores.push({ campo: "tramos", mensaje: "Agrega al menos un tramo." });
  if (datos.tramos.length > 20)
    errores.push({ campo: "tramos", mensaje: "Un viaje no puede pasar de 20 tramos." });

  datos.tramos.forEach((tramo, indice) => {
    if (!indices.has(indice)) return;
    const numero = indice + 1;
    const en = (campo: string, mensaje: string) => errores.push({ tramo: numero, campo, mensaje });

    if (tramo.origen.trim() === "") en("origen", "Escribe el origen.");
    else if (largo(tramo.origen, 255)) en("origen", "El origen no puede pasar de 255 caracteres.");
    if (tramo.destino.trim() === "") en("destino", "Escribe el destino.");
    else if (largo(tramo.destino, 255))
      en("destino", "El destino no puede pasar de 255 caracteres.");
    if (largo(tramo.ruta, 100)) en("ruta", "La ruta no puede pasar de 100 caracteres.");
    if (largo(tramo.lugar_carga, 255))
      en("lugar_carga", "El lugar de carga no puede pasar de 255 caracteres.");
    if (largo(tramo.instrucciones, 2000))
      en("instrucciones", "Las instrucciones no pueden pasar de 2000 caracteres.");

    for (const campo of CAMPOS_DE_HORARIO) {
      if (!completo(tramo[campo]))
        en(campo, `Escribe la fecha y hora de ${ETIQUETAS_DE_HORARIO[campo].articulo}.`);
    }

    // Orden estricto dentro del tramo (R13), solo con los cuatro horarios.
    if (CAMPOS_DE_HORARIO.every((campo) => completo(tramo[campo]))) {
      for (let i = 1; i < CAMPOS_DE_HORARIO.length; i++) {
        const campo = CAMPOS_DE_HORARIO[i]!;
        const anterior = CAMPOS_DE_HORARIO[i - 1]!;
        if (instante(tramo[campo]) <= instante(tramo[anterior])) {
          en(
            campo,
            `${ETIQUETAS_DE_HORARIO[campo].titulo} tiene que ser después de ${ETIQUETAS_DE_HORARIO[anterior].articulo} (${tramo[anterior].hora.slice(0, 5)}).`,
          );
        }
      }
    }

    // Regreso a origen (R15).
    if (!tramo.requiere_regreso_origen) {
      if (!vacio(tramo.regreso_origen))
        en(
          "regreso_origen",
          "El tramo no requiere regreso a origen: quita ese horario o marca la casilla.",
        );
    } else if (vacio(tramo.regreso_origen)) {
      // Sin hora, la ocupación termina en la descarga: no es error.
    } else if (!completo(tramo.regreso_origen)) {
      en("regreso_origen", "Escribe la fecha y hora del regreso a origen.");
    } else if (
      completo(tramo.descarga) &&
      instante(tramo.regreso_origen) <= instante(tramo.descarga)
    ) {
      en(
        "regreso_origen",
        `El regreso a origen tiene que ser después de la descarga (${tramo.descarga.hora.slice(0, 5)}).`,
      );
    }

    // Fecha anterior a hoy (R16): solo los horarios nuevos o que cambiaron de
    // valor respecto del guardado; los que no cambian no se revisan.
    for (const campo of CAMPOS_DE_HORARIO) {
      const horario = tramo[campo];
      if (completo(horario) && horario.fecha < hoy && !sinCambiar(opciones, indice, campo, horario))
        en(campo, "Este horario no puede ser de un día anterior a hoy.");
    }
    if (
      tramo.requiere_regreso_origen &&
      completo(tramo.regreso_origen) &&
      tramo.regreso_origen.fecha < hoy &&
      !sinCambiar(opciones, indice, "regreso_origen", tramo.regreso_origen)
    )
      en("regreso_origen", "Este horario no puede ser de un día anterior a hoy.");
  });

  // Tramos encadenados (R14/R27): cada salida, después de la descarga del
  // tramo anterior en el orden del viaje. Los vecinos no editables cuentan
  // como contexto; el error solo se apunta en el tramo validado.
  const contexto = new Set<number>([...indices, ...(opciones.vecinos ?? [])]);
  const ordenados = datos.tramos
    .map((tramo, indice) => ({ tramo, indice }))
    .filter(({ indice }) => contexto.has(indice))
    .sort((a, b) => a.indice - b.indice);
  for (let i = 1; i < ordenados.length; i++) {
    const anterior = ordenados[i - 1]!.tramo;
    const actual = ordenados[i]!.tramo;
    if (!indices.has(ordenados[i]!.indice)) continue;
    if (!completo(anterior.descarga) || !completo(actual.salida_patio)) continue;
    if (instante(actual.salida_patio) <= instante(anterior.descarga)) {
      errores.push({
        tramo: ordenados[i]!.indice + 1,
        campo: "salida_patio",
        mensaje: `Este tramo tiene que salir después de la descarga del tramo ${ordenados[i - 1]!.indice + 1} (${anterior.descarga.hora.slice(0, 5)}).`,
      });
    }
  }

  return errores;
}

const esquemaHorario = z.object({ fecha: z.string(), hora: z.string() });
const esquemaTramo = z.object({
  ruta: z.string(),
  origen: z.string(),
  lugar_carga: z.string(),
  destino: z.string(),
  instrucciones: z.string(),
  requiere_regreso_origen: z.boolean(),
  regreso_origen: esquemaHorario,
  salida_patio: esquemaHorario,
  cita_carga: esquemaHorario,
  salida_carga: esquemaHorario,
  descarga: esquemaHorario,
});

/**
 * Esquema de Zod para TanStack Form (R55). Los errores de orden y de fechas
 * se anexan con la ruta del subcampo de hora, para que el error se vea junto
 * al horario que los explica.
 */
export function esquemaProgramacion(hoy: string, opciones: OpcionesDeValidacion = {}) {
  const esquema = z.object({
    cliente_id: z.union([z.number(), z.string()]),
    folio: z.string(),
    fecha_inicio: z.string(),
    unidad_id: z.union([z.number(), z.string()]),
    operador_id: z.union([z.number(), z.string()]),
    tramos: z.array(esquemaTramo),
  });
  return esquema.superRefine((datos, ctx) => {
    for (const error of validarProgramacion(datos, hoy, opciones)) {
      const esDeHorario =
        error.campo === "regreso_origen" ||
        (CAMPOS_DE_HORARIO as readonly string[]).includes(error.campo);
      const path =
        error.tramo === undefined
          ? [error.campo]
          : esDeHorario
            ? ["tramos", error.tramo - 1, error.campo, "hora"]
            : ["tramos", error.tramo - 1, error.campo];
      ctx.addIssue({ code: "custom", path, message: error.mensaje });
    }
  });
}
