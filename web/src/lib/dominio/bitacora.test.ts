// @vitest-environment happy-dom
import { describe, expect, it } from "vitest";

import { cambiosDeEvento, etiquetaDeAccion, resumenDeCambios, textoDeNota } from "./bitacora";

describe("R8: formato legible de eventos de bitácora", () => {
  it("R8: convierte acciones conocidas de operación y administración a etiquetas en español", () => {
    expect(etiquetaDeAccion("nota_agregada")).toBe("Nota agregada");
    expect(etiquetaDeAccion("seguimiento")).toBe("Seguimiento");
    expect(etiquetaDeAccion("gps")).toBe("GPS actualizado");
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
    expect(resumen.cambios).toEqual(["Estado: completado → en_curso"]);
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
});
