// @vitest-environment happy-dom
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

import {
  ETIQUETAS_ACCION,
  autorDeEvento,
  cambiosDeEvento,
  etiquetaDeAccion,
  etiquetaDeEntidad,
  resumenDeCambios,
  textoDeNota,
} from "./bitacora";

describe("R8: formato legible de eventos de bitácora", () => {
  it("R8: convierte acciones conocidas de operación y administración a etiquetas en español", () => {
    expect(etiquetaDeAccion("nota_agregada")).toBe("Nota agregada");
    expect(etiquetaDeAccion("seguimiento")).toBe("Seguimiento");
    expect(etiquetaDeAccion("gps")).toBe("GPS actualizado");
    expect(etiquetaDeAccion("ubicacion_actualizada")).toBe("Ubicación actualizada");
    expect(etiquetaDeAccion("estado_viaje")).toBe("Estado del viaje");
    expect(etiquetaDeAccion("estado_tramo")).toBe("Estado del tramo");
    expect(etiquetaDeAccion("uso_ruta")).toBe("Uso de ruta");
    expect(etiquetaDeAccion("reapertura")).toBe("Reapertura de viaje");
    expect(etiquetaDeAccion("registrar_incidencia")).toBe("Incidencia registrada");
    expect(etiquetaDeAccion("estado_incidencia")).toBe("Estado de incidencia");
    expect(etiquetaDeAccion("anular_incidencia")).toBe("Incidencia anulada");
    expect(etiquetaDeAccion("enviar_papelera")).toBe("Enviado a papelera");
    expect(etiquetaDeAccion("restaurar")).toBe("Restaurado de papelera");
    expect(etiquetaDeAccion("solicitud_creada")).toBe("Solicitud creada");
    expect(etiquetaDeAccion("solicitud_aplicada")).toBe("Solicitud aplicada");
    expect(etiquetaDeAccion("solicitud_rechazada")).toBe("Solicitud rechazada");
    expect(etiquetaDeAccion("programacion_corregida")).toBe("Programación corregida");
    expect(etiquetaDeAccion("folio_corregido")).toBe("Folio corregido");

    expect(etiquetaDeAccion("cliente_creado")).toBe("Cliente creado");
    expect(etiquetaDeAccion("cliente_renombrado")).toBe("Cliente renombrado");
    expect(etiquetaDeAccion("cliente_desactivado")).toBe("Cliente desactivado");
    expect(etiquetaDeAccion("cliente_reactivado")).toBe("Cliente reactivado");
    expect(etiquetaDeAccion("usuario_creado")).toBe("Usuario creado");
    expect(etiquetaDeAccion("usuario_renombrado")).toBe("Usuario renombrado");
    expect(etiquetaDeAccion("rol_cambiado")).toBe("Rol cambiado");
    expect(etiquetaDeAccion("clientes_asignados")).toBe("Clientes asignados");
    expect(etiquetaDeAccion("usuario_desactivado")).toBe("Usuario desactivado");
    expect(etiquetaDeAccion("usuario_reactivado")).toBe("Usuario reactivado");
    expect(etiquetaDeAccion("usuario_vinculado")).toBe("Usuario vinculado");
    expect(etiquetaDeAccion("correo_cambiado")).toBe("Correo cambiado");
  });

  it("unión 15: las acciones del portal del cliente tienen etiqueta en español, sin guion bajo", () => {
    for (const [accion, etiqueta] of [
      ["viaje_creado", "Viaje creado"],
      ["viaje_corregido", "Viaje corregido"],
      ["tramo_creado", "Tramo creado"],
      ["tramo_corregido", "Tramo corregido"],
      ["despacho_creado", "Despacho creado"],
      ["despacho_corregido", "Despacho corregido"],
      ["unidad_creada", "Unidad creada"],
      ["unidad_reactivada", "Unidad reactivada"],
      ["unidad_cambiada", "Unidad cambiada"],
      ["operador_creado", "Operador creado"],
      ["operador_cambiado", "Operador cambiado"],
      ["operador_baja", "Operador dado de baja"],
      ["contacto_creado", "Contacto creado"],
      ["contacto_cambiado", "Contacto cambiado"],
      ["contacto_baja", "Contacto dado de baja"],
      ["ruta_agregada", "Ruta agregada"],
      ["ruta_cambiada", "Ruta cambiada"],
      ["ruta_oculta", "Ruta oculta"],
    ] as const) {
      expect(etiquetaDeAccion(accion), accion).toBe(etiqueta);
      expect(etiqueta).not.toContain("_");
    }
    // Sin JSON: un evento del portal se lee como líneas campo a campo.
    expect(
      cambiosDeEvento({
        accion: "tramo_corregido",
        antes: { destino: "Patio Querétaro" },
        despues: { destino: "Patio Silao" },
      }),
    ).toEqual(["Destino: Patio Querétaro → Patio Silao"]);
  });

  it("unión 15: lo que escribe una persona se muestra tal cual (corchetes y guiones bajos incluidos)", () => {
    const lineas = cambiosDeEvento({
      accion: "ruta_agregada",
      antes: null,
      despues: {
        etiqueta: "[Norte] SA → PATIO_NORTE",
        ruta: "RUTA_SUR",
        origen: "PATIO_NORTE",
        lugar_carga: "[Norte] SA",
        destino: "PATIO_SUR",
        instrucciones: "Entregar en [familia_Norte]",
      },
    });
    expect(lineas.join("\n")).toContain("[Norte] SA");
    expect(lineas.join("\n")).toContain("PATIO_NORTE");
    expect(lineas.join("\n")).toContain("PATIO_SUR");
    expect(lineas.join("\n")).toContain("familia_Norte");
    expect(lineas.join("\n")).not.toContain("Formato no reconocido");
    for (const linea of lineas) {
      expect(linea, linea).not.toMatch(/[{}]/);
      expect(linea, linea).not.toContain("— → —");
    }
  });

  it("union-19/R12: los eventos del enlace se leen con etiquetas del dominio y sin token ni URL", () => {
    expect(etiquetaDeAccion("enlace_creado")).toBe("Enlace creado");
    expect(etiquetaDeAccion("enlace_actualizado")).toBe("Enlace actualizado");
    expect(etiquetaDeAccion("enlace_revocado")).toBe("Enlace revocado");

    const lineas = cambiosDeEvento({
      accion: "enlace_actualizado",
      antes: { mostrar_horarios: true, mostrar_operador: false, token: "secreto-uno" },
      despues: {
        mostrar_horarios: false,
        mostrar_operador: true,
        mostrar_mapa: true,
        vence_el: "2026-12-23T12:00:00-06:00",
        token: "secreto-dos",
        token_hash: "huella-secreta",
        url: "/s/secreto-dos",
      },
      motivo: null,
    });
    expect(lineas).toContain("Horarios programados y reales: Sí → No");
    expect(lineas).toContain("Nombre del operador: No → Sí");
    expect(lineas).toContain("Mapa de la ruta: — → Sí");
    expect(lineas.join("\n")).toContain("Vencimiento: — → 23/12/2026 12:00");
    const texto = lineas.join("\n");
    expect(texto).not.toContain("secreto");
    expect(texto).not.toContain("huella-secreta");
    expect(texto).not.toContain("/s/");
    expect(texto).not.toMatch(/_/);
  });

  it("R8: muestra una acción desconocida de forma legible sin lanzar errores", () => {
    expect(etiquetaDeAccion("seguimiento_guardado")).toBe("Seguimiento guardado");
    expect(etiquetaDeAccion("evento_futuro_raro")).toBe("Evento futuro raro");
    expect(etiquetaDeAccion("")).toBe("Evento");
  });

  it("R8: convierte antes, después y motivo en líneas legibles en español", () => {
    const lineas = cambiosDeEvento({
      accion: "seguimiento",
      antes: { descarga_real: null },
      despues: { descarga_real: "2026-12-16T12:30:00-06:00" },
      motivo: null,
    });
    expect(lineas).toEqual(["Descarga real: — → 16/12/2026 12:30"]);

    const resumen = resumenDeCambios({
      accion: "reapertura",
      antes: { estado: "completado" },
      despues: { estado: "en_curso" },
      motivo: "Faltó registrar vacío",
    });
    expect(resumen.cambios).toEqual(["Estado: Completado → En curso"]);
    expect(resumen.motivo).toBe("Faltó registrar vacío");
  });

  it("R8: extrae el texto de nota_agregada y maneja valores no-objeto", () => {
    const eventoNota = {
      accion: "nota_agregada",
      antes: null,
      despues: { texto: "Se avisó al cliente." },
      motivo: null,
    };
    expect(textoDeNota(eventoNota)).toBe("Se avisó al cliente.");
    expect(cambiosDeEvento(eventoNota)).toEqual([]);

    expect(
      cambiosDeEvento({
        accion: "gps",
        antes: null,
        despues: "En ruta",
        motivo: null,
      }),
    ).toEqual(["Después: En ruta"]);
  });

  it("B2/R8: la solicitud creada abre «cambios» por campo y no muestra ids internos ni JSON", () => {
    // Forma real de 0011_solicitudes.sql: despues {estado, cambios:{...programados}, despachos:[ids], tramo_id}.
    const lineas = cambiosDeEvento({
      accion: "solicitud_creada",
      antes: null,
      despues: {
        estado: "pendiente",
        cambios: {
          cita_carga: "2026-12-11T09:10:00-06:00",
          origen: "Patio León",
          destino: "Patio Querétaro",
        },
        despachos: [12, 98],
        tramo_id: 12,
      },
      motivo: null,
    });
    expect(lineas).toEqual(
      expect.arrayContaining([
        "Estado: — → Pendiente",
        "Cita de carga: — → 11/12/2026 09:10",
        "Origen: — → Patio León",
        "Destino: — → Patio Querétaro",
      ]),
    );
    for (const linea of lineas) {
      expect(linea).not.toMatch(/[{}[\]"']/);
      expect(linea).not.toMatch(/Despachos|Tramo id/);
    }
  });

  it("B2/R8: la reapertura cuenta los tramos y no muestra el id devuelto", () => {
    // Forma real de monitoreo.rs: despues {id, estado_previo, tramos:[ids]}.
    expect(
      cambiosDeEvento({
        accion: "reapertura",
        antes: null,
        despues: { id: 101, estado_previo: "completado", tramos: [30, 31] },
        motivo: null,
      }),
    ).toEqual(["Estado previo: — → Completado", "Tramos: — → 2"]);
  });

  it("B2/R8: el estado del viaje no muestra la línea «Id» interna", () => {
    // Forma real: antes {estado}, despues {id, estado}.
    expect(
      cambiosDeEvento({
        accion: "estado_viaje",
        antes: { estado: "planificado" },
        despues: { id: 101, estado: "en_curso" },
        motivo: null,
      }),
    ).toEqual(["Estado: Programado → En curso"]);
  });

  it("B2/R8: una lista de ids se muestra como cantidad y una de textos con comas", () => {
    // Forma real de la 14 (0012): antes/despues {clientes:[ids]}.
    expect(
      cambiosDeEvento({
        accion: "clientes_asignados",
        antes: { clientes: [1] },
        despues: { clientes: [1, 2] },
        motivo: null,
      }),
    ).toEqual(["Clientes: 1 → 2"]);
    // Forma real de la 15 (catálogos): despues {campos_cambiados:[nombres]}.
    expect(
      cambiosDeEvento({
        accion: "unidad_cambiada",
        antes: null,
        despues: { campos_cambiados: ["telefonos", "correos"] },
        motivo: null,
      }),
    ).toEqual(["Campos cambiados: — → Teléfonos, Correos"]);
  });

  it("N2-web2/R8: una lista de ids del mismo tamaño con distintos ids dice «(con cambios)»", () => {
    expect(
      cambiosDeEvento({
        accion: "clientes_asignados",
        antes: { clientes: [1] },
        despues: { clientes: [2] },
        motivo: null,
      }),
    ).toEqual(["Clientes: 1 → 1 (con cambios)"]);
  });

  it("N2-web2/R8: un código de estado se lee con su etiqueta, no con el código interno", () => {
    expect(
      cambiosDeEvento({
        accion: "estado_viaje",
        antes: { estado: "completado" },
        despues: { estado: "en_curso" },
        motivo: null,
      }),
    ).toEqual(["Estado: Completado → En curso"]);
  });

  it("B6/R8: los estados de una incidencia se leen con su etiqueta, no con el código interno", () => {
    expect(
      cambiosDeEvento({
        accion: "estado_incidencia",
        antes: { estado: "abierta" },
        despues: { estado: "en_seguimiento" },
        motivo: null,
      }),
    ).toEqual(["Estado: Abierta → En seguimiento"]);
    expect(
      cambiosDeEvento({
        accion: "estado_incidencia",
        antes: { estado: "en_seguimiento" },
        despues: { estado: "resuelta" },
        motivo: null,
      }),
    ).toEqual(["Estado: En seguimiento → Resuelta"]);
    expect(
      cambiosDeEvento({
        accion: "registrar_incidencia",
        antes: { estado: null },
        despues: { estado: "abierta" },
        motivo: null,
      }),
    ).toEqual(["Estado: — → Abierta"]);
  });

  it("B6/R8: todo valor de estado de las migraciones tiene etiqueta legible", () => {
    // Valores de las columnas `estado` en db/migrations/*.sql: los enums
    // viajes_estado y viaje_tramos_estado y solicitudes_edicion_tramo_estado
    // de 0001, y el CHECK de estados_incidencia de 0009.
    const valores: Array<[string, string]> = [
      ["planificado", "Programado"],
      ["en_curso", "En curso"],
      ["completado", "Completado"],
      ["cancelado", "Cancelado"],
      ["pendiente", "Pendiente"],
      ["en_revision", "En revisión"],
      ["aplicada", "Aplicada"],
      ["rechazada", "Rechazada"],
      ["cancelada", "Cancelada"],
      ["abierta", "Abierta"],
      ["en_seguimiento", "En seguimiento"],
      ["resuelta", "Resuelta"],
    ];
    for (const [valor, etiqueta] of valores) {
      expect(
        cambiosDeEvento({
          accion: "estado_incidencia",
          antes: { estado: null },
          despues: { estado: valor },
          motivo: null,
        }),
        valor,
      ).toEqual([`Estado: — → ${etiqueta}`]);
    }
  });

  it("B6/R8: el origen viaje y seguimiento conservan su etiqueta", () => {
    expect(
      cambiosDeEvento({
        accion: "seguimiento",
        antes: { origen: "viaje" },
        despues: { origen: "seguimiento" },
        motivo: null,
      }),
    ).toEqual(["Origen: Viaje → Seguimiento"]);
  });

  it("N2-web2/R8: dos objetos anidados con el mismo campo muestran las dos líneas", () => {
    expect(
      cambiosDeEvento({
        accion: "programacion_corregida",
        antes: {
          cita_carga: "2026-12-11T09:00:00-06:00",
          cambios: { cita_carga: "2026-12-11T10:00:00-06:00" },
        },
        despues: {
          cita_carga: "2026-12-11T11:00:00-06:00",
          cambios: { cita_carga: "2026-12-11T12:00:00-06:00" },
        },
        motivo: null,
      }),
    ).toEqual([
      "Cita de carga: 11/12/2026 09:00 → 11/12/2026 11:00",
      "Cita de carga: 11/12/2026 10:00 → 11/12/2026 12:00",
    ]);
  });

  it("B2/R8: una forma desconocida no muestra JSON y un evento de solo ids no deja líneas", () => {
    const lineas = cambiosDeEvento({
      accion: "evento_futuro",
      antes: null,
      despues: { raro: { anidado: { profundo: "x" } }, lista_mixta: [1, "dos", true] },
      motivo: null,
    });
    for (const linea of lineas) expect(linea).not.toMatch(/[{}[\]"']/);
    expect(lineas).toEqual(
      expect.arrayContaining(["Profundo: — → x", "Lista mixta: — → 1, dos, Sí"]),
    );
    expect(
      cambiosDeEvento({
        accion: "estado_viaje",
        antes: null,
        despues: { id: 5, tramo_id: 9 },
        motivo: null,
      }),
    ).toEqual([]);
  });

  it("B2/R8: gps_estado como texto JSON (forma exacta de monitoreo.rs:190) muestra conceptos y oculta estado sin cambio", () => {
    const antesGps = JSON.stringify([
      { key: "desactivar_puerta", status: "pending", ok: false },
      { key: "paro_motor", status: "pending", ok: false },
      { key: "boton_panico", status: "ok", ok: true },
      { key: "motor_puerta", status: "pending", ok: false },
      { key: "camara", status: "na", ok: false },
      { key: "ubicacion_correcta", status: "pending", ok: false },
    ]);
    const despuesGps = JSON.stringify([
      { key: "desactivar_puerta", status: "ok", ok: true },
      { key: "paro_motor", status: "pending", ok: false },
      { key: "boton_panico", status: "ok", ok: true },
      { key: "motor_puerta", status: "na", ok: false },
      { key: "camara", status: "na", ok: false },
      { key: "ubicacion_correcta", status: "pending", ok: false },
    ]);
    const lineas = cambiosDeEvento({
      accion: "gps",
      antes: { id: 12, gps_estado: antesGps, gps_timestamp: "2026-12-16T10:00:00-06:00" },
      despues: {
        id: 12,
        estado: "en_curso",
        gps_estado: despuesGps,
        gps_timestamp: "2026-12-16T10:15:00-06:00",
      },
      motivo: null,
    });
    expect(lineas).toEqual([
      "Desactivar puertas: Pendiente → Validado",
      "Paro de motor de puerta: Pendiente → No aplica",
      "Hora GPS: 16/12/2026 10:00 → 16/12/2026 10:15",
    ]);
    for (const linea of lineas) expect(linea).not.toMatch(/[{}[\]_]/);
  });

  it("B2/R8: gps_estado conserva texto libre heredado y oculta JSON no reconocido", () => {
    expect(
      cambiosDeEvento({
        accion: "gps",
        antes: { id: 12, gps_estado: "Carr. 45D km 120, Gto." },
        despues: { id: 12, gps_estado: "Carr. 57 km 180, Qro." },
      }),
    ).toEqual(["Estado GPS: Carr. 45D km 120, Gto. → Carr. 57 km 180, Qro."]);

    const noReconocido = cambiosDeEvento({
      accion: "gps",
      antes: { id: 12, gps_estado: '{"desconocido":1}' },
      despues: { id: 12, gps_estado: "[1,2,3" },
    });
    for (const linea of noReconocido) expect(linea).not.toMatch(/[{}[\]_]/);
  });

  it("B2/M3: todas las formas de api/src/casos, cli y migrations son legibles sin llaves, corchetes ni guiones bajos", () => {
    const eventos = [
      {
        accion: "seguimiento",
        antes: { id: 12, salida_patio_real: null },
        despues: { id: 12, salida_patio_real: "2026-12-16T08:00:00-06:00", estado: "en_curso" },
      },
      {
        accion: "rol_cambiado",
        antes: { rol: "cliente_lector", origen: "pendiente" },
        despues: { rol: "cliente_editor", origen: "decision" },
      },
      {
        accion: "registrar_incidencia",
        antes: { direccion: null },
        despues: { origen: "viaje", tipo: "demora", direccion: undefined, severidad: "alta" },
      },
      {
        accion: "reapertura",
        antes: null,
        despues: { id: 5, estado_previo: "completado", tramos: [1, 2] },
      },
      {
        accion: "clientes_asignados",
        antes: { clientes: [1] },
        despues: { clientes: [1, 2] },
      },
      {
        accion: "usuario_vinculado",
        antes: { clerk_user_id: null },
        despues: { clerk_user_id: "user_123" },
      },
      {
        accion: "correo_cambiado",
        antes: null,
        despues: null,
      },
    ];
    for (const ev of eventos) {
      for (const linea of cambiosDeEvento(ev)) {
        expect(linea).not.toMatch(/[{}[\]]/);
        expect(linea).not.toMatch(/\b[a-z]+_[a-z]+\b/);
      }
    }
    expect(
      cambiosDeEvento({
        accion: "seguimiento",
        antes: { salida_patio_real: null },
        despues: { salida_patio_real: "2026-12-16T08:00:00-06:00" },
      }),
    ).toEqual(["Salida de patio real: — → 16/12/2026 08:00"]);
    expect(
      cambiosDeEvento({
        accion: "rol_cambiado",
        antes: { rol: "cliente_lector", origen: "pendiente" },
        despues: { rol: "cliente_editor", origen: "decision" },
      }),
    ).toEqual(["Rol: Cliente lector → Cliente editor", "Origen: Pendiente → Decisión"]);
    expect(
      cambiosDeEvento({
        accion: "registrar_incidencia",
        antes: { direccion: null },
        despues: { direccion: undefined },
      }),
    ).toEqual([]);
  });

  it("unión 15: las formas reales de los eventos del portal se leen sin llaves, corchetes, guiones bajos ni «— → —»", () => {
    // Formas tal como las guardan api/src/casos/viajes/programacion.rs,
    // programar_viaje.rs, corregir_programacion.rs, casos/catalogos/* y
    // las funciones tracker_prog_* de la 0015.
    const eventos = [
      {
        accion: "viaje_creado",
        antes: null,
        despues: {
          unidad_id: 201,
          operador_id: 21,
          fecha_inicio: "2026-12-16",
          fecha_fin: "2026-12-17",
        },
      },
      {
        accion: "tramo_creado",
        antes: null,
        despues: {
          ruta: "León - Querétaro",
          origen: "Patio León",
          lugar_carga: "Planta 2",
          destino: "Patio Querétaro",
          instrucciones: "Llamar al llegar.",
          salida_patio: "2026-12-16T08:00:00-06:00",
          cita_carga: "2026-12-16T09:00:00-06:00",
          salida_carga: "2026-12-16T10:00:00-06:00",
          descarga_programada: "2026-12-16T18:00:00-06:00",
          requiere_regreso_origen: true,
          regreso_origen_programado: "2026-12-16T20:00:00-06:00",
        },
      },
      {
        accion: "despacho_creado",
        antes: null,
        despues: { fecha_programada: "2026-12-16" },
      },
      {
        accion: "folio_corregido",
        antes: { folio: "F-1" },
        despues: { folio: "F-1B" },
      },
      {
        accion: "tramo_corregido",
        antes: { destino: "Patio Querétaro", salida_patio: "2026-12-17T08:00:00-06:00" },
        despues: { destino: "Patio Silao", salida_patio: "2026-12-17T22:00:00-06:00" },
      },
      {
        accion: "despacho_corregido",
        antes: {
          folio: "F-1",
          destino: "Patio Querétaro",
          salida_patio_programada: "2026-12-17T08:00:00-06:00",
        },
        despues: {
          folio: "F-1B",
          destino: "Patio Silao",
          salida_patio_programada: "2026-12-17T22:00:00-06:00",
        },
      },
      {
        accion: "viaje_corregido",
        antes: { fecha_inicio: "2026-12-16", fecha_fin: "2026-12-17" },
        despues: { fecha_inicio: "2026-12-16", fecha_fin: "2026-12-18" },
      },
      {
        accion: "unidad_creada",
        antes: null,
        despues: {
          economico: "LB-300",
          placas: "GTO3000",
          operador_id: 3,
          operador: "Alberto Nava Ruiz",
          equipos: "GPS-1",
          campos_cambiados: ["telefonos"],
        },
      },
      {
        accion: "unidad_reactivada",
        antes: {
          activo: false,
          placas: "GTO2099",
          operador_id: 4,
          operador: "Operador Dado de Baja",
        },
        despues: { activo: true, placas: "NUEVA-1", operador_id: null, operador: null },
      },
      {
        accion: "unidad_cambiada",
        antes: { economico: "LB-202", placas: "GTO2026" },
        despues: { economico: "LB-212", placas: null, campos_cambiados: ["telefonos"] },
      },
      {
        accion: "operador_creado",
        antes: null,
        despues: { nombre: "Rosa Íñiguez", campos_cambiados: ["telefonos"] },
      },
      {
        accion: "operador_cambiado",
        antes: { nombre: "Alberto Nava Ruiz" },
        despues: { nombre: "Alberto Nava", campos_cambiados: ["telefonos"] },
      },
      {
        accion: "operador_baja",
        antes: { activo: true },
        despues: { activo: false },
      },
      {
        accion: "contacto_creado",
        antes: null,
        despues: {
          nombre: "Julia Vera",
          cargo: "Jefa de turno",
          acciones: "Llamar\nAvisar",
          campos_cambiados: ["telefonos", "correos"],
        },
      },
      {
        accion: "contacto_cambiado",
        antes: { prioridad: null },
        despues: { prioridad: "Alta", campos_cambiados: ["telefonos", "correos"] },
      },
      {
        accion: "contacto_baja",
        antes: { activo: true },
        despues: { activo: false },
      },
      {
        accion: "ruta_agregada",
        antes: null,
        despues: {
          etiqueta: "Patio León → Patio Querétaro",
          ruta: "León - Querétaro",
          origen: "Patio León",
          lugar_carga: "Planta 2",
          destino: "Patio Querétaro",
          instrucciones: "Llamar",
        },
      },
      {
        accion: "ruta_cambiada",
        antes: {
          ruta: null,
          origen: "PATIO LEON",
          lugar_carga: "PLANTA 2",
          destino: "Patio Querétaro",
          instrucciones: "Guardada",
        },
        despues: {
          ruta: "R-1",
          origen: "Patio León",
          lugar_carga: "Planta 2",
          destino: "Patio Querétaro",
          instrucciones: "Nueva",
        },
      },
      {
        accion: "ruta_oculta",
        antes: { etiqueta: "Patio León → Patio Querétaro", activo: true },
        despues: { etiqueta: "Patio León → Patio Querétaro", activo: false },
      },
      {
        accion: "ruta_oculta",
        antes: null,
        despues: { etiqueta: "Patio León → Patio Querétaro", activo: false },
      },
    ];
    for (const evento of eventos) {
      expect(etiquetaDeAccion(evento.accion), evento.accion).not.toContain("_");
      const lineas = cambiosDeEvento(evento);
      expect(lineas.length, evento.accion).toBeGreaterThan(0);
      for (const linea of lineas) {
        expect(linea, `${evento.accion}: ${linea}`).not.toMatch(/[{}[\]]/);
        expect(linea, `${evento.accion}: ${linea}`).not.toMatch(/\b[a-z]+_[a-z]+\b/);
        expect(linea, `${evento.accion}: ${linea}`).not.toContain("— → —");
      }
    }
    // El lugar de carga tiene su etiqueta completa, no el texto por defecto.
    expect(
      cambiosDeEvento({
        accion: "ruta_cambiada",
        antes: { lugar_carga: "PLANTA 2" },
        despues: { lugar_carga: "Planta 2" },
      }),
    ).toEqual(["Lugar de carga: PLANTA 2 → Planta 2"]);
  });

  it("M4/R8: una lista de objetos tampoco muestra JSON crudo", () => {
    const lineas = cambiosDeEvento({
      accion: "evento_futuro",
      antes: null,
      despues: { items: [{ nombre: "Uno" }, { nombre: "Dos" }] },
    });
    expect(lineas).toEqual(["Items: — → Uno, Dos"]);
    for (const linea of lineas) expect(linea).not.toMatch(/[{}[\]]/);
  });

  it("B5/R8: textos que empiezan con «[» o «{», GPS heredado con «[» y origen libre se muestran literales", () => {
    expect(
      cambiosDeEvento({
        accion: "registrar_incidencia",
        antes: null,
        despues: {
          notas: "[URGENTE] Llanta trasera, se avisó al cliente",
          instrucciones: "{ver correo}",
        },
      }),
    ).toEqual([
      "Notas: — → [URGENTE] Llanta trasera, se avisó al cliente",
      "Instrucciones: — → {ver correo}",
    ]);

    expect(
      cambiosDeEvento({
        accion: "cliente_renombrado",
        antes: { nombre: "[Norte] SA" },
        despues: { nombre: "[Norte] SA de CV" },
      }),
    ).toEqual(["Nombre: [Norte] SA → [Norte] SA de CV"]);

    expect(
      cambiosDeEvento({
        accion: "registrar_incidencia",
        antes: null,
        despues: { notas: "[1,2]" },
      }),
    ).toEqual(["Notas: — → [1,2]"]);

    expect(
      cambiosDeEvento({
        accion: "gps",
        antes: { id: 12, gps_estado: "[Patio] Carr. 57" },
        despues: { id: 12, gps_estado: "Carr. 57 km 180, Qro." },
      }),
    ).toEqual(["Estado GPS: [Patio] Carr. 57 → Carr. 57 km 180, Qro."]);

    expect(
      cambiosDeEvento({
        accion: "solicitud_creada",
        antes: { origen: "PATIO_NORTE" },
        despues: { origen: "PATIO_SUR" },
      }),
    ).toEqual(["Origen: PATIO_NORTE → PATIO_SUR"]);
  });

  it("M7/M12/R8: oculta tramo_activado, etiqueta Severidad y lee completo Lugar de carga", () => {
    expect(
      cambiosDeEvento({
        accion: "estado_tramo",
        antes: { id: 12, estado: "en_curso" },
        despues: { id: 12, estado: "completado", tramo_activado: 13 },
      }),
    ).toEqual(["Estado: En curso → Completado"]);

    expect(
      cambiosDeEvento({
        accion: "registrar_incidencia",
        antes: null,
        despues: {
          severidad: "alta",
          lugar_carga: "Andén 4 Norte",
        },
      }),
    ).toEqual(["Severidad: — → Alta", "Lugar de carga: — → Andén 4 Norte"]);
  });

  // 16 (3g): la lista sale del código —literales de acción en los casos de
  // importación e informes y las listas de la 0017—, no de memoria. Si la
  // API suma una acción sin etiqueta, esta prueba cae.
  it("R8/R22: toda acción de importación e informes tiene etiqueta en español", () => {
    const raizApi = join(import.meta.dirname, "../../../../api/src");
    const leerDir = (dir: string) =>
      readdirSync(join(raizApi, dir))
        .filter((n) => n.endsWith(".rs"))
        .map((n) => readFileSync(join(raizApi, dir, n), "utf8"));
    const textos = [
      ...leerDir("casos/importaciones"),
      ...leerDir("casos/informes"),
      readFileSync(join(raizApi, "db/informes_guardados.rs"), "utf8"),
      readFileSync(
        join(import.meta.dirname, "../../../../db/migrations/0017_importar_informes.sql"),
        "utf8",
      ),
    ];
    const descubiertas = new Set<string>();
    for (const texto of textos) {
      for (const coincidencia of texto.matchAll(/["']((?:plantilla|lote|informe)_[a-z_]+)["']/g)) {
        descubiertas.add(coincidencia[1]!);
      }
    }
    expect([...descubiertas].sort()).toEqual(
      [
        "informe_guardado",
        "informe_reemplazado",
        "informe_retirado",
        "lote_importado",
        "lote_validado",
        "plantilla_cambiada",
        "plantilla_creada",
        "plantilla_reactivada",
      ].sort(),
    );
    for (const accion of descubiertas) {
      expect(ETIQUETAS_ACCION[accion], `falta etiqueta para ${accion}`).toBeTruthy();
      expect(etiquetaDeAccion(accion)).toBe(ETIQUETAS_ACCION[accion]);
    }
    expect(etiquetaDeAccion("plantilla_creada")).toBe("Plantilla creada");
    expect(etiquetaDeAccion("plantilla_reactivada")).toBe("Plantilla reactivada");
    expect(etiquetaDeAccion("lote_validado")).toBe("Lote validado");
    expect(etiquetaDeAccion("lote_importado")).toBe("Lote importado");
    expect(etiquetaDeAccion("informe_guardado")).toBe("Informe guardado");
    expect(etiquetaDeAccion("informe_reemplazado")).toBe("Informe reemplazado");
    expect(etiquetaDeAccion("informe_retirado")).toBe("Informe retirado");
  });

  it("R9: etiqueta mensaje, aviso_operador, mensaje_enviado, aviso_operador_whatsapp, orígenes y códigos desconocidos", () => {
    expect(etiquetaDeEntidad("mensaje")).toBe("Mensaje");
    expect(etiquetaDeEntidad("aviso_operador")).toBe("Aviso al operador");
    expect(etiquetaDeEntidad("entidad_futura")).toBe("Entidad futura");
    expect(etiquetaDeAccion("mensaje_enviado")).toBe("Mensaje enviado");
    expect(etiquetaDeAccion("aviso_operador_whatsapp")).toBe("Aviso al operador por WhatsApp");
    expect(etiquetaDeAccion("codigo_desconocido_99")).toBe("Codigo desconocido 99");
    expect(
      cambiosDeEvento({ accion: "mensaje_enviado", antes: null, despues: { origen: "monitoreo" } }),
    ).toEqual(["Origen: — → Monitoreo"]);
    expect(
      cambiosDeEvento({ accion: "mensaje_enviado", antes: null, despues: { origen: "cliente" } }),
    ).toEqual(["Origen: — → Cliente"]);
    expect(
      cambiosDeEvento({ accion: "mensaje_enviado", antes: null, despues: { origen: "regla" } }),
    ).toEqual(["Origen: — → Aviso de monitoreo"]);
    expect(
      cambiosDeEvento({
        accion: "mensaje_enviado",
        antes: null,
        despues: { origen: "sensor_externo" },
      }),
    ).toEqual(["Origen: — → sensor_externo"]);
  });

  it("R9: nunca muestra texto del mensaje, teléfono ni URL de WhatsApp aunque lleguen en el evento", () => {
    expect(
      cambiosDeEvento({
        accion: "mensaje_enviado",
        antes: null,
        despues: {
          origen: "cliente",
          cuerpo: "Texto privado del cliente",
          texto: "Texto privado",
          mensaje: "Texto privado",
          telefono: "5512345678",
          telefonos: "5512345678",
          wa_me_url: "https://wa.me/525512345678",
          url: "https://wa.me/525512345678",
        },
      }),
    ).toEqual(["Origen: — → Cliente"]);

    expect(
      cambiosDeEvento({
        accion: "aviso_operador_whatsapp",
        antes: null,
        despues: {
          telefono: "5512345678",
          telefonos: "5512345678",
          mensaje: "Aviso privado",
          wa_me_url: "https://wa.me/525512345678",
          url: "https://wa.me/525512345678",
        },
      }),
    ).toEqual([]);
  });

  it("R9: autorDeEvento usa la regla cuando no hay persona", () => {
    expect(autorDeEvento({ actor_nombre: "", regla_proponente: "Aviso por retraso" })).toBe(
      "Aviso por retraso",
    );
    expect(autorDeEvento({ actor_nombre: "Ana", regla_proponente: "Aviso por retraso" })).toBe(
      "Ana",
    );
  });
});
