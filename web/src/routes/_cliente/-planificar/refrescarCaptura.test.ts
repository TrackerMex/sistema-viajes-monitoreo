// R53, R58 y R62: las reglas puras de la captura de Planificar.
import { describe, expect, it } from "vitest";

import { tramoVacio, type DatosDeProgramacion } from "../../../lib/dominio/programacion";
import { claveDelFormulario } from "./busqueda";
import {
  datosDelViaje,
  describirChoques,
  moverFechasPropuestas,
  refrescarCaptura,
} from "./captura";
import type { TramoDetalle, ViajeDetalle } from "./envio";
import { textoDeHorario } from "./textos";

const HOY = "2026-12-16";

function tramo(numero: number, datos: Partial<TramoDetalle> = {}): TramoDetalle {
  const hora = (h: number) => `${HOY}T${String(numero * 4 + h).padStart(2, "0")}:00:00-06:00`;
  return {
    id: 1000 + numero,
    tramo_numero: numero,
    viaje_id: 201,
    estado: "pendiente",
    dia_captura: HOY,
    ruta: "",
    origen: `Origen ${numero}`,
    lugar_carga: "",
    destino: `Destino ${numero}`,
    instrucciones: "",
    salida_patio: hora(0),
    cita_carga: hora(1),
    salida_carga: hora(2),
    descarga_programada: hora(3),
    requiere_regreso_origen: false,
    regreso_origen_programado: null,
    con_retraso: false,
    created_at: HOY,
    updated_at: HOY,
    es_favorito: false,
    es_ruta_frecuente: false,
    incidencias: [],
    veces_usada: 0,
    ...datos,
  };
}

function viaje(version: string, tramos: TramoDetalle[], folio = "TN-1"): ViajeDetalle {
  return {
    id: 201,
    version,
    folio,
    tramos,
    cliente_id: 1,
    cliente_nombre: "Transportes Uno",
    con_incidencias: false,
    con_retraso: false,
    created_at: HOY,
    updated_at: HOY,
    economico: "101",
    es_multi_dia: false,
    estado: "planificado",
    fecha_inicio: HOY,
    fecha_fin: HOY,
    total_tramos: tramos.length,
    tramos_completados: 0,
    unidad_id: 11,
  };
}

/** Lo que hay en el formulario después de que la persona cambió algo. */
function capturar(
  anterior: ViajeDetalle,
  cambio: (datos: DatosDeProgramacion) => void,
  modo: "corregir" | "agregar-tramo" = "corregir",
) {
  const capturado = structuredClone(datosDelViaje(modo, anterior, HOY));
  cambio(capturado);
  return (nuevo: ViajeDetalle) => refrescarCaptura({ modo, hoy: HOY, anterior, nuevo, capturado });
}

describe("R58/R62: otra versión del viaje al corregir", () => {
  it("R58: conserva lo cambiado, toma lo demás y suma los tramos nuevos del viaje", () => {
    const llega = capturar(viaje("v1", [tramo(1), tramo(2)]), (datos) => {
      datos.folio = "TN-9";
      datos.tramos[1]!.destino = "Celaya";
    });
    const { datos, iniciales, perdidos } = llega(
      viaje("v2", [tramo(1, { origen: "Silao" }), tramo(2, { origen: "Irapuato" }), tramo(3)]),
    );
    expect(datos.folio).toBe("TN-9");
    expect(datos.tramos.map(({ origen, destino }) => [origen, destino])).toEqual([
      ["Silao", "Destino 1"],
      ["Irapuato", "Celaya"],
      ["Origen 3", "Destino 3"],
    ]);
    expect(iniciales.tramos[1]!.destino).toBe("Destino 2");
    expect(perdidos).toEqual([]);
  });

  it("R58: un horario es un solo dato: no junta la hora capturada con la fecha que llega", () => {
    const llega = capturar(viaje("v1", [tramo(1)]), (datos) => {
      datos.tramos[0]!.descarga.hora = "09:30";
    });
    const { datos } = llega(
      viaje("v2", [tramo(1, { descarga_programada: "2026-12-17T08:00:00-06:00" })]),
    );
    expect(datos.tramos[0]!.descarga).toEqual({ fecha: HOY, hora: "09:30" });
  });

  it("R58: la casilla de regreso y su horario se conservan juntos", () => {
    const conRegreso = {
      requiere_regreso_origen: true,
      regreso_origen_programado: `${HOY}T20:00:00-06:00`,
    };
    const llega = capturar(viaje("v1", [tramo(1, conRegreso)]), (datos) => {
      datos.tramos[0]!.regreso_origen.hora = "21:00";
    });
    const { datos } = llega(viaje("v2", [tramo(1)]));
    expect(datos.tramos[0]).toMatchObject({
      requiere_regreso_origen: true,
      regreso_origen: { fecha: HOY, hora: "21:00" },
    });
  });

  it("R58/R62: nombra el folio y los cambios de un tramo terminado o que ya no está", () => {
    const llega = capturar(viaje("v1", [tramo(1), tramo(2), tramo(3)]), (datos) => {
      datos.folio = "TN-9";
      datos.tramos[0]!.instrucciones = "Con sello";
      datos.tramos[1]!.requiere_regreso_origen = true;
      datos.tramos[1]!.regreso_origen = { fecha: HOY, hora: "23:00" };
    });
    const { datos, perdidos } = llega(
      viaje("v2", [tramo(1, { estado: "completado" }), tramo(3)], "TN-2"),
    );
    expect(datos.folio).toBe("TN-2");
    expect(datos.tramos).toHaveLength(2);
    expect(datos.tramos[0]!.instrucciones).toBe("");
    expect(perdidos).toEqual([
      "Folio «TN-9»",
      "Tramo 1: instrucciones «Con sello»",
      "Tramo 2: regreso a origen 16 dic. 23:00",
    ]);
  });
});

describe("R9/R58: lo que cambió la persona y también cambió en el viaje", () => {
  const conRegreso = {
    requiere_regreso_origen: true,
    regreso_origen_programado: `${HOY}T20:00:00-06:00`,
  };
  /** Cómo se le dice, con lo que queda en el formulario. */
  const textos = (
    { datos, choques }: ReturnType<typeof refrescarCaptura>,
    guardado: ViajeDetalle,
  ) => describirChoques(new Set(choques), guardado, datos);

  it("R9: nombra cada dato con el valor guardado, también el que quedó en blanco o sin regreso", () => {
    const llega = capturar(
      viaje("v1", [tramo(1, { ...conRegreso, instrucciones: "Con sello" }), tramo(2)]),
      (datos) => {
        datos.folio = "TN-9";
        datos.tramos[0]!.instrucciones = "Sin sello";
        datos.tramos[0]!.regreso_origen.hora = "21:00";
        datos.tramos[1]!.cita_carga.hora = "09:30";
      },
    );
    const nuevo = viaje(
      "v2",
      [tramo(1), tramo(2, { cita_carga: `${HOY}T09:45:00-06:00` })],
      "TN-2",
    );
    expect(textos(llega(nuevo), nuevo)).toEqual([
      "Folio «TN-2»",
      "Tramo 1: instrucciones en blanco, sin regreso a origen",
      "Tramo 2: cita de carga 16 dic. 09:45",
    ]);
  });

  it("R9: no es un choque si solo cambió un lado, si los dos dicen lo mismo o si solo hay espacios", () => {
    const llega = capturar(viaje("v1", [tramo(1)]), (datos) => {
      datos.folio = "TN-9";
      datos.tramos[0]!.origen = "Silao ";
      datos.tramos[0]!.destino = "Destino 1 ";
    });
    const nuevo = viaje("v2", [
      tramo(1, { origen: "Silao", destino: "Celaya", lugar_carga: "Andén 4" }),
    ]);
    const refrescada = llega(nuevo);
    expect(textos(refrescada, nuevo)).toEqual([]);
    expect(refrescada.perdidos).toEqual([]);
  });

  it("R9: el tramo se reconoce por su id aunque cambie de número, y con otra versión vale el último valor", () => {
    const llega = capturar(viaje("v1", [tramo(1), tramo(2)]), (datos) => {
      datos.tramos[1]!.destino = "Celaya";
    });
    const segundo = { ...tramo(2, { destino: "Toluca" }), tramo_numero: 1 };
    const v2 = viaje("v2", [segundo]);
    const refrescada = llega(v2);
    expect(textos(refrescada, v2)).toEqual(["Tramo 1: destino «Toluca»"]);
    const v3 = viaje("v3", [{ ...segundo, destino: "Lerma" }]);
    expect(textos(refrescada, v3)).toEqual(["Tramo 1: destino «Lerma»"]);
  });
});

describe("R58: otra versión del viaje al agregar un tramo", () => {
  it("R58: el tramo capturado queda completo después de los que trae el viaje", () => {
    const llega = capturar(
      viaje("v1", [tramo(1)]),
      (datos) => {
        datos.tramos[1]!.origen = "Querétaro";
      },
      "agregar-tramo",
    );
    const { datos } = llega(viaje("v2", [tramo(1), tramo(2)]));
    expect(datos.tramos.map(({ origen }) => origen)).toEqual(["Origen 1", "Origen 2", "Querétaro"]);
  });

  it("R53/R58: si todavía no captura nada, la fecha se propone con la última descarga nueva", () => {
    const llega = capturar(viaje("v1", [tramo(1)]), () => {}, "agregar-tramo");
    const { datos, iniciales } = llega(
      viaje("v2", [tramo(1, { descarga_programada: "2026-12-18T08:00:00-06:00" })]),
    );
    expect(datos.tramos.at(-1)).toEqual(tramoVacio("2026-12-18"));
    expect(datos).toEqual(iniciales);
  });
});

describe("R53: fechas propuestas", () => {
  it("R53: mueve horarios y regreso, y respeta las fechas cambiadas a mano de su tramo", () => {
    const base = { ...tramoVacio("2026-12-31"), regreso_origen: { fecha: "2027-01-01", hora: "" } };
    const movidos = moverFechasPropuestas(
      [base, base],
      2,
      (indice, campo) => indice === 1 && campo === "descarga",
    );
    expect(movidos[0]!.descarga.fecha).toBe("2027-01-02");
    expect(movidos[0]!.regreso_origen.fecha).toBe("2027-01-03");
    expect(movidos[1]!.descarga.fecha).toBe("2026-12-31");
    expect(movidos[1]!.salida_patio.fecha).toBe("2027-01-02");
  });
});

describe("R51 y R56: clave del formulario y textos", () => {
  it.each([
    [{}, "crear:nuevo"],
    [{ modo: "crear" }, "crear:nuevo"],
    [{ modo: "corregir" }, "crear:nuevo"],
    [{ viaje: 201, modo: "corregir" }, "corregir:201"],
    [{ viaje: "201", modo: "agregar-tramo" }, "agregar-tramo:201"],
    [{ duplicar: 201 }, "duplicar:201"],
  ])("R51: %o pide el formulario %s", (busqueda, clave) => {
    expect(claveDelFormulario(busqueda)).toBe(clave);
  });

  it("R56: un horario se escribe con su día y marca lo que falta", () => {
    expect(textoDeHorario({ fecha: "2026-12-16", hora: "08:40" })).toBe("16 dic. 08:40");
    expect(textoDeHorario({ fecha: "2026-12-16", hora: "" })).toBe("16 dic. —");
    expect(textoDeHorario({ fecha: "", hora: "08:40" })).toBe("— 08:40");
  });
});
