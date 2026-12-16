// R12–R16 y R55: el esquema de programación de la web da el mismo resultado
// que domain/programacion.rs (orden estricto, tramos encadenados y regreso).
// La última sección recorre los casos compartidos de
// `api/tests/fixtures/programacion/casos.json` (los crea la parte A).
import { readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

import { partesEnCdmx } from "./fechas";
import {
  esquemaProgramacion,
  tramoValidoParaPruebas,
  validarProgramacion,
  type DatosDeProgramacion,
  type HorarioCapturado,
  type TramoFormulario,
} from "./programacion";

const HOY = "2026-12-16";

function datos(tramos: DatosDeProgramacion["tramos"]): DatosDeProgramacion {
  return {
    cliente_id: 1,
    folio: "TN-1",
    fecha_inicio: HOY,
    unidad_id: 10,
    operador_id: 5,
    tramos,
  };
}

describe("R55: validarProgramacion (R12–R16)", () => {
  it("R55: un tramo en orden estricto no tiene errores", () => {
    expect(validarProgramacion(datos([tramoValidoParaPruebas()]), HOY)).toEqual([]);
  });

  it("R12: faltan folio, unidad, operador, origen, destino y horarios", () => {
    const errores = validarProgramacion(
      {
        ...datos([{ ...tramoValidoParaPruebas(), origen: "", destino: "  " }]),
        folio: "",
        unidad_id: "",
        operador_id: "",
      },
      HOY,
    );
    expect(errores.map((e) => e.campo)).toEqual(
      expect.arrayContaining(["folio", "unidad_id", "operador_id", "origen", "destino"]),
    );
    const sinHorario = tramoValidoParaPruebas();
    sinHorario.salida_patio = { fecha: "", hora: "" };
    expect(validarProgramacion(datos([sinHorario]), HOY)).toContainEqual(
      expect.objectContaining({ campo: "salida_patio", tramo: 1 }),
    );
  });

  it("R13/R55: horarios iguales o fuera de orden nombran el campo y la hora anterior", () => {
    const tramo = tramoValidoParaPruebas();
    tramo.cita_carga = { fecha: HOY, hora: "08:40" };
    expect(validarProgramacion(datos([tramo]), HOY)).toContainEqual({
      tramo: 1,
      campo: "cita_carga",
      mensaje: "La cita de carga tiene que ser después de la salida de patio (08:40).",
    });
    const tramo2 = tramoValidoParaPruebas();
    tramo2.descarga = { fecha: HOY, hora: "10:00" };
    expect(validarProgramacion(datos([tramo2]), HOY).some((e) => e.campo === "descarga")).toBe(
      true,
    );
  });

  it("R14/R55: el tramo siguiente sale después de la descarga del anterior, también otro día", () => {
    const segundo = tramoValidoParaPruebas();
    segundo.salida_patio = { fecha: "2026-12-17", hora: "01:00" };
    segundo.cita_carga = { fecha: "2026-12-17", hora: "02:00" };
    segundo.salida_carga = { fecha: "2026-12-17", hora: "03:00" };
    segundo.descarga = { fecha: "2026-12-17", hora: "05:00" };
    expect(validarProgramacion(datos([tramoValidoParaPruebas(), segundo]), HOY)).toEqual([]);
    segundo.salida_patio = { fecha: HOY, hora: "18:00" };
    const errores = validarProgramacion(datos([tramoValidoParaPruebas(), segundo]), HOY);
    expect(errores).toContainEqual(expect.objectContaining({ tramo: 2, campo: "salida_patio" }));
    expect(errores.find((e) => e.campo === "salida_patio")?.mensaje).toContain(
      "después de la descarga del tramo 1",
    );
  });

  it("R15: el regreso es opcional, posterior a la descarga y solo si se requiere", () => {
    const conRegreso = tramoValidoParaPruebas();
    conRegreso.requiere_regreso_origen = true;
    conRegreso.regreso_origen = { fecha: HOY, hora: "19:00" };
    expect(validarProgramacion(datos([conRegreso]), HOY)).toEqual([]);
    conRegreso.regreso_origen = { fecha: HOY, hora: "18:00" };
    expect(validarProgramacion(datos([conRegreso]), HOY)).toContainEqual(
      expect.objectContaining({ campo: "regreso_origen" }),
    );
    const sinRequerir = tramoValidoParaPruebas();
    sinRequerir.regreso_origen = { fecha: HOY, hora: "20:00" };
    expect(validarProgramacion(datos([sinRequerir]), HOY)).toContainEqual(
      expect.objectContaining({ campo: "regreso_origen" }),
    );
  });

  it("R16: una fecha anterior a hoy se rechaza; una hora pasada de hoy se acepta", () => {
    const ayer = tramoValidoParaPruebas();
    ayer.salida_patio = { fecha: "2026-12-15", hora: "23:00" };
    ayer.cita_carga = { fecha: "2026-12-16", hora: "01:00" };
    expect(validarProgramacion(datos([ayer]), HOY)).toContainEqual(
      expect.objectContaining({ campo: "salida_patio" }),
    );
    const temprano = tramoValidoParaPruebas();
    temprano.salida_patio = { fecha: HOY, hora: "00:01" };
    temprano.cita_carga = { fecha: HOY, hora: "00:02" };
    temprano.salida_carga = { fecha: HOY, hora: "00:03" };
    temprano.descarga = { fecha: HOY, hora: "00:04" };
    expect(validarProgramacion(datos([temprano]), HOY)).toEqual([]);
  });

  it("R16: corregir no revisa contra hoy los horarios que no cambian", () => {
    const tramo = tramoValidoParaPruebas();
    tramo.salida_patio = { fecha: "2026-12-15", hora: "08:00" };
    tramo.cita_carga = { fecha: "2026-12-15", hora: "09:00" };
    tramo.salida_carga = { fecha: "2026-12-15", hora: "10:00" };
    tramo.descarga = { fecha: "2026-12-15", hora: "12:00" };
    const errores = validarProgramacion(datos([tramo]), HOY, {
      camposGenerales: [],
      instantesOriginales: [
        {
          salida_patio: "2026-12-15T08:00:00-06:00",
          cita_carga: "2026-12-15T09:00:00-06:00",
          salida_carga: "2026-12-15T10:00:00-06:00",
          descarga: "2026-12-15T12:00:00-06:00",
        },
      ],
    });
    expect(errores).toEqual([]);
  });

  it("R11: límites de textos y de número de tramos", () => {
    const largo = tramoValidoParaPruebas();
    largo.origen = "x".repeat(256);
    expect(validarProgramacion(datos([largo]), HOY)).toContainEqual(
      expect.objectContaining({ campo: "origen" }),
    );
    const muchos = Array.from({ length: 21 }, () => tramoValidoParaPruebas());
    expect(validarProgramacion(datos(muchos), HOY)).toContainEqual(
      expect.objectContaining({ campo: "tramos" }),
    );
  });
});

describe("REV-A/6, REV-K/5, REV-B/11: correcciones de la revisión web", () => {
  it("R14/REV-A: el tramo no editable cuenta como vecino (R27)", () => {
    const primero = tramoValidoParaPruebas();
    primero.descarga = { fecha: HOY, hora: "18:00" };
    const segundo = tramoValidoParaPruebas();
    segundo.salida_patio = { fecha: HOY, hora: "07:00" };
    segundo.cita_carga = { fecha: HOY, hora: "08:00" };
    segundo.salida_carga = { fecha: HOY, hora: "09:00" };
    segundo.descarga = { fecha: HOY, hora: "10:00" };
    const errores = validarProgramacion(datos([primero, segundo]), HOY, {
      indices: [1],
      vecinos: [0],
      camposGenerales: [],
    });
    expect(errores).toContainEqual(expect.objectContaining({ tramo: 2, campo: "salida_patio" }));
  });

  it("R16/REV-K: la descarga guardada de ayer sin cambiar no se revisa; si cambia a otra pasada, sí", () => {
    const tramo = tramoValidoParaPruebas();
    tramo.salida_patio = { fecha: "2026-12-15", hora: "08:00" };
    tramo.cita_carga = { fecha: "2026-12-15", hora: "09:00" };
    tramo.salida_carga = { fecha: "2026-12-15", hora: "10:00" };
    tramo.descarga = { fecha: "2026-12-15", hora: "12:00" };
    const instantesOriginales = [
      {
        salida_patio: "2026-12-15T08:00:00-06:00",
        cita_carga: "2026-12-15T09:00:00-06:00",
        salida_carga: "2026-12-15T10:00:00-06:00",
        descarga: "2026-12-15T12:00:00-06:00",
      },
    ];
    expect(
      validarProgramacion(datos([tramo]), HOY, { instantesOriginales, camposGenerales: [] }),
    ).toEqual([]);
    tramo.descarga = { fecha: "2026-12-15", hora: "13:00" };
    expect(
      validarProgramacion(datos([tramo]), HOY, { instantesOriginales, camposGenerales: [] }),
    ).toContainEqual(expect.objectContaining({ campo: "descarga" }));
  });

  it("R55/REV-B: una hora fuera de rango (99:99, 24:00) se marca como horario faltante", () => {
    const tramo = tramoValidoParaPruebas();
    tramo.cita_carga = { fecha: HOY, hora: "99:99" };
    expect(validarProgramacion(datos([tramo]), HOY)).toContainEqual(
      expect.objectContaining({ tramo: 1, campo: "cita_carga" }),
    );
    tramo.cita_carga = { fecha: HOY, hora: "24:00" };
    expect(validarProgramacion(datos([tramo]), HOY)).toContainEqual(
      expect.objectContaining({ tramo: 1, campo: "cita_carga" }),
    );
    tramo.cita_carga = { fecha: HOY, hora: "23:59" };
    tramo.salida_carga = { fecha: "2026-12-17", hora: "00:30" };
    tramo.descarga = { fecha: "2026-12-17", hora: "01:00" };
    expect(
      validarProgramacion(datos([tramo]), HOY).filter((e) => e.campo === "cita_carga"),
    ).toEqual([]);
  });

  it("R55: camposGenerales permite validar solo el folio (corregir)", () => {
    const errores = validarProgramacion(
      {
        ...datos([tramoValidoParaPruebas()]),
        folio: "",
        unidad_id: "",
        operador_id: "",
        cliente_id: "",
      },
      HOY,
      { camposGenerales: ["folio"] },
    );
    expect(errores.map((e) => e.campo)).toEqual(["folio"]);
  });
});

describe("R55: el esquema de Zod (TanStack Form)", () => {
  it("R55: el esquema rechaza la cita antes de la salida y acepta el orden", () => {
    const esquema = esquemaProgramacion(HOY);
    expect(esquema.safeParse(datos([tramoValidoParaPruebas()])).success).toBe(true);
    const tramo = tramoValidoParaPruebas();
    tramo.cita_carga = { fecha: HOY, hora: "08:00" };
    const resultado = esquema.safeParse(datos([tramo]));
    expect(resultado.success).toBe(false);
    if (!resultado.success) {
      expect(resultado.error.issues).toContainEqual(
        expect.objectContaining({
          path: ["tramos", 0, "cita_carga", "hora"],
          message: expect.stringContaining("después de la salida de patio"),
        }),
      );
    }
  });
});

interface TramoDeCaso {
  origen?: string | null;
  destino?: string | null;
  ruta?: string | null;
  lugar_carga?: string | null;
  instrucciones?: string | null;
  salida_patio?: string | null;
  cita_carga?: string | null;
  salida_carga?: string | null;
  descarga_programada?: string | null;
  requiere_regreso_origen?: boolean | null;
  regreso_origen_programado?: string | null;
}

interface CasoCompartido {
  nombre: string;
  requisito: string;
  hoy: string;
  tramos: TramoDeCaso[];
  guardados?: TramoDeCaso[];
  error: { campo: string; regla: string } | null;
}

const casosCompartidos = JSON.parse(
  readFileSync(join(process.cwd(), "../api/tests/fixtures/programacion/casos.json"), "utf8"),
) as { casos: CasoCompartido[] };

function horarioDeCaso(valor: string | null | undefined): HorarioCapturado {
  return valor ? partesEnCdmx(valor) : { fecha: "", hora: "" };
}

function tramoDeCaso(tramo: TramoDeCaso): TramoFormulario {
  return {
    ruta: tramo.ruta ?? "",
    origen: tramo.origen ?? "",
    lugar_carga: tramo.lugar_carga ?? "",
    destino: tramo.destino ?? "",
    instrucciones: tramo.instrucciones ?? "",
    requiere_regreso_origen: tramo.requiere_regreso_origen ?? false,
    regreso_origen: horarioDeCaso(tramo.regreso_origen_programado),
    salida_patio: horarioDeCaso(tramo.salida_patio),
    cita_carga: horarioDeCaso(tramo.cita_carga),
    salida_carga: horarioDeCaso(tramo.salida_carga),
    descarga: horarioDeCaso(tramo.descarga_programada),
  };
}

describe("Casos compartidos con Rust (api/tests/fixtures/programacion/casos.json)", () => {
  it("hay casos cargados", () => {
    expect(casosCompartidos.casos.length).toBeGreaterThan(10);
  });

  for (const caso of casosCompartidos.casos) {
    it(`${caso.requisito}: ${caso.nombre}`, () => {
      const errores = validarProgramacion(datos(caso.tramos.map(tramoDeCaso)), caso.hoy, {
        camposGenerales: [],
        instantesOriginales: caso.guardados?.map((guardado) => ({
          salida_patio: guardado.salida_patio ?? null,
          cita_carga: guardado.cita_carga ?? null,
          salida_carga: guardado.salida_carga ?? null,
          descarga: guardado.descarga_programada ?? null,
          regreso_origen: guardado.regreso_origen_programado ?? null,
        })),
      });
      if (caso.error === null) {
        expect(errores).toEqual([]);
        return;
      }
      const esperado = /^tramos\[(\d+)\]\.(\w+)$/.exec(caso.error.campo);
      expect(esperado, `campo del caso ${caso.error.campo}`).not.toBeNull();
      const campo =
        esperado![2] === "descarga_programada"
          ? "descarga"
          : esperado![2] === "regreso_origen_programado"
            ? "regreso_origen"
            : esperado![2];
      expect(errores).toHaveLength(1);
      expect(errores[0]).toMatchObject({ tramo: Number(esperado![1]), campo });
    });
  }
});
