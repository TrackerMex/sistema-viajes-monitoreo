// R57, R61 y R62: construcción de los cuerpos de envío y matriz de corrección.
import { describe, expect, it } from "vitest";

import { tramoVacio, type DatosDeProgramacion } from "../../../lib/dominio/programacion";
import {
  cuerpoCorregir,
  cuerpoCrear,
  datosDesdeViaje,
  matrizDeCorreccion,
  type ViajeDetalle,
} from "./envio";

const HOY = "2026-12-16";

function viaje(): ViajeDetalle {
  return {
    id: 201,
    folio: "TN-48340",
    cliente_id: 2,
    cliente_nombre: "Logística Bajío",
    con_incidencias: false,
    con_retraso: false,
    created_at: `${HOY}T05:00:00-06:00`,
    economico: "101",
    es_multi_dia: false,
    operador: "Juan Pérez",
    version: "v1",
    estado: "planificado",
    fecha_inicio: HOY,
    fecha_fin: HOY,
    total_tramos: 1,
    tramos_completados: 0,
    unidad_id: 11,
    updated_at: `${HOY}T05:00:00-06:00`,
    tramos: [
      {
        con_retraso: false,
        created_at: `${HOY}T05:00:00-06:00`,
        updated_at: `${HOY}T05:00:00-06:00`,
        es_favorito: false,
        es_ruta_frecuente: false,
        incidencias: [],
        veces_usada: 0,
        viaje_id: 201,
        id: 1001,
        tramo_numero: 1,
        estado: "pendiente",
        dia_captura: HOY,
        ruta: "León → Querétaro",
        origen: "Patio León",
        lugar_carga: "Planta Silao",
        destino: "Patio Querétaro",
        instrucciones: "Caseta 2",
        salida_patio: `${HOY}T08:40:00-06:00`,
        cita_carga: `${HOY}T09:00:00-06:00`,
        salida_carga: `${HOY}T10:00:00-06:00`,
        descarga_programada: `${HOY}T18:00:00-06:00`,
        requiere_regreso_origen: false,
        regreso_origen_programado: null,
      },
    ],
  };
}

describe("R57: cuerpo de creación", () => {
  it("R57: arma el POST /viajes con RFC 3339 de CDMX y sin fecha_inicio", () => {
    const datos = datosDesdeViaje(viaje(), { folio: " TN-1 " });
    datos.operador_id = 5;
    const cuerpo = cuerpoCrear(datos);
    expect(cuerpo).toMatchObject({
      cliente_id: 2,
      folio: "TN-1",
      unidad_id: 11,
      operador_id: 5,
    });
    expect(cuerpo).not.toHaveProperty("fecha_inicio");
    expect(cuerpo.tramos[0]).toMatchObject({
      origen: "Patio León",
      salida_patio: "2026-12-16T08:40:00-06:00",
      descarga_programada: "2026-12-16T18:00:00-06:00",
      requiere_regreso_origen: false,
      regreso_origen_programado: null,
    });
  });
});

describe("R61: duplicar", () => {
  it("R61: los datos desde el viaje traen folio vacío y los horarios en campos fecha/hora de CDMX", () => {
    const datos = datosDesdeViaje(viaje());
    expect(datos.folio).toBe("");
    expect(datos.unidad_id).toBe(11);
    // El detalle no trae operador_id: se resuelve desde la unidad en el formulario.
    expect(datos.operador_id).toBe("");
    expect(datos.tramos[0]?.salida_patio).toEqual({ fecha: HOY, hora: "08:40" });
    expect(datos.tramos[0]?.instrucciones).toBe("Caseta 2");
  });
});

describe("R62: matriz de corrección por tramo", () => {
  it("R62: editable solo si está abierto, tiene despacho y su día de captura es hoy", () => {
    const base = (viaje().tramos ?? [])[0]!;
    expect(matrizDeCorreccion(base, HOY)).toMatchObject({ editable: true });
    expect(matrizDeCorreccion({ ...base, estado: "completado" }, HOY)).toMatchObject({
      editable: false,
      causa: "terminado",
    });
    expect(matrizDeCorreccion({ ...base, dia_captura: null }, HOY)).toMatchObject({
      editable: false,
      causa: "sin_despacho",
    });
    expect(matrizDeCorreccion({ ...base, dia_captura: "2026-12-15" }, HOY)).toMatchObject({
      editable: false,
      causa: "otro_dia",
    });
  });
});

describe("R62: cuerpo de corrección solo con lo que cambió", () => {
  it("R62: sin cambios manda un cuerpo vacío; al cambiar un horario manda solo ese campo del tramo", () => {
    const original = viaje();
    const datos = datosDesdeViaje(original, { folio: original.folio });
    expect(cuerpoCorregir(datos, original)).toEqual({});
    datos.tramos[0]!.cita_carga = { fecha: HOY, hora: "09:30" };
    expect(cuerpoCorregir(datos, original)).toEqual({
      tramos: [{ id: 1001, cita_carga: "2026-12-16T09:30:00-06:00" }],
    });
    datos.folio = "TN-NUEVO";
    expect(cuerpoCorregir(datos, original)).toMatchObject({ folio: "TN-NUEVO" });
  });

  it("N1/R62: un tramo sin cambios con un horario faltante no lanza ni entra en el cuerpo", () => {
    const original = viaje();
    original.tramos = [{ ...original.tramos![0]!, cita_carga: null, estado: "completado" }];
    const datos = datosDesdeViaje(original, { folio: original.folio });
    expect(() => cuerpoCorregir(datos, original)).not.toThrow();
    expect(cuerpoCorregir(datos, original)).toEqual({});
    datos.tramos[0]!.ruta = "Ruta nueva";
    expect(cuerpoCorregir(datos, original)).toEqual({
      tramos: [{ id: 1001, ruta: "Ruta nueva" }],
    });
  });

  it("R62: si faltan números de tramo, cada cambio va al tramo que se corrigió", () => {
    const original = viaje();
    const base = original.tramos![0]!;
    original.tramos = [1, 3, 4].map((numero) => ({
      ...base,
      id: 1000 + numero,
      tramo_numero: numero,
      origen: `Origen ${numero}`,
    }));
    const datos = datosDesdeViaje(original, { folio: original.folio });
    expect(cuerpoCorregir(datos, original)).toEqual({});
    datos.tramos[2]!.destino = "Celaya";
    expect(cuerpoCorregir(datos, original)).toEqual({ tramos: [{ id: 1004, destino: "Celaya" }] });
  });

  it("R62: un tramo nuevo vacío no entra en la corrección", () => {
    const original = viaje();
    const datos: DatosDeProgramacion = {
      ...datosDesdeViaje(original, { folio: original.folio }),
      tramos: [...datosDesdeViaje(original, { folio: original.folio }).tramos, tramoVacio(HOY)],
    };
    expect(cuerpoCorregir(datos, original)).toEqual({});
  });
});
