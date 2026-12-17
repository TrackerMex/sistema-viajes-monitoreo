// API sintética para las pruebas de navegador: `page.route` responde las
// rutas de `/api/v2` con datos inventados y deterministas (sin red, sin
// secretos, sin .env). Las fechas de hoy salen de la zona America/Mexico_City
// en tiempo de ejecución, como las calcularía la API real.
import type { Page, Route } from "@playwright/test";

import type { components } from "../src/lib/api/tipos";

type Viaje = components["schemas"]["Viaje"];
type Tramo = components["schemas"]["Tramo"];

/** Hoy en America/Mexico_City, `AAAA-MM-DD`. */
export function hoyEnCdmx(): string {
  return new Intl.DateTimeFormat("en-CA", {
    timeZone: "America/Mexico_City",
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
  }).format(new Date());
}

function instante(hoy: string, hora: string): string {
  return `${hoy}T${hora}-06:00`;
}

function tramo(base: Partial<Tramo> & Pick<Tramo, "id" | "viaje_id" | "tramo_numero">): Tramo {
  return {
    con_retraso: false,
    created_at: instante(hoyEnCdmx(), "07:00:00"),
    updated_at: instante(hoyEnCdmx(), "07:00:00"),
    estado: "pendiente",
    es_favorito: false,
    es_ruta_frecuente: false,
    incidencias: [],
    requiere_regreso_origen: false,
    veces_usada: 0,
    ...base,
  };
}

function viajeDestacado(hoy: string): Viaje {
  const tramo1 = tramo({
    id: 1001,
    viaje_id: 101,
    tramo_numero: 1,
    ruta: "Ruta Uno",
    origen: "Patio León",
    lugar_carga: "Planta Silao",
    destino: "Patio Querétaro",
    estado: "completado",
    con_retraso: false,
    salida_patio: instante(hoy, "06:00:00"),
    cita_carga: instante(hoy, "07:00:00"),
    salida_carga: instante(hoy, "08:00:00"),
    descarga_programada: instante(hoy, "10:00:00"),
    salida_patio_real: instante(hoy, "06:12:00"),
    cita_carga_real: instante(hoy, "07:41:00"),
    salida_carga_real: instante(hoy, "09:52:00"),
    descarga_real: instante(hoy, "10:05:00"),
  });
  const tramo2 = tramo({
    id: 1002,
    viaje_id: 101,
    tramo_numero: 2,
    ruta: "Ruta Dos",
    origen: "Patio Querétaro",
    lugar_carga: "Patio Querétaro",
    destino: "Bodega Celaya",
    estado: "en_curso",
    con_retraso: true,
    salida_patio: instante(hoy, "11:00:00"),
    cita_carga: instante(hoy, "12:00:00"),
    salida_carga: instante(hoy, "13:00:00"),
    descarga_programada: instante(hoy, "18:00:00"),
    salida_patio_real: instante(hoy, "11:05:00"),
    cita_carga_real: instante(hoy, "12:12:00"),
    gps_estado: "En ruta",
    gps_timestamp: instante(hoy, "11:45:00"),
  });
  return {
    id: 101,
    folio: "TN-48291",
    cliente_id: 1,
    cliente_nombre: "Transportes del Norte",
    unidad_id: 11,
    economico: "TN-101",
    operador: "Juan Pérez",
    estado: "en_curso",
    con_retraso: true,
    con_incidencias: false,
    fecha_inicio: hoy,
    fecha_fin: hoy,
    es_multi_dia: false,
    total_tramos: 2,
    tramos_completados: 1,
    primera_salida: instante(hoy, "06:00:00"),
    ultima_descarga: instante(hoy, "18:00:00"),
    created_at: instante(hoy, "05:00:00"),
    updated_at: instante(hoy, "11:45:00"),
    tramos: [tramo1, tramo2],
  };
}

function viajeEnCurso(hoy: string): Viaje {
  return {
    id: 102,
    folio: "TN-48305",
    cliente_id: 2,
    cliente_nombre: "Logística Bajío",
    unidad_id: 12,
    economico: "LB-201",
    operador: "Ana Torres",
    estado: "en_curso",
    con_retraso: false,
    con_incidencias: false,
    fecha_inicio: hoy,
    fecha_fin: hoy,
    es_multi_dia: false,
    total_tramos: 1,
    tramos_completados: 0,
    primera_salida: instante(hoy, "07:00:00"),
    ultima_descarga: instante(hoy, "15:00:00"),
    created_at: instante(hoy, "06:00:00"),
    updated_at: instante(hoy, "10:00:00"),
    tramos: [
      tramo({
        id: 1003,
        viaje_id: 102,
        tramo_numero: 1,
        ruta: "Ruta Tres",
        origen: "Patio Querétaro",
        destino: "Patio León",
        estado: "en_curso",
        salida_patio: instante(hoy, "07:00:00"),
        cita_carga: instante(hoy, "08:00:00"),
        salida_carga: instante(hoy, "09:00:00"),
        descarga_programada: instante(hoy, "15:00:00"),
        salida_patio_real: instante(hoy, "07:02:00"),
      }),
    ],
  };
}

function viajePlanificado(hoy: string): Viaje {
  return {
    id: 103,
    folio: "TN-48311",
    cliente_id: 1,
    cliente_nombre: "Transportes del Norte",
    unidad_id: 13,
    economico: "TN-105",
    operador: "Luis Hernández",
    estado: "planificado",
    con_retraso: false,
    con_incidencias: true,
    fecha_inicio: hoy,
    fecha_fin: hoy,
    es_multi_dia: false,
    total_tramos: 1,
    tramos_completados: 0,
    primera_salida: instante(hoy, "16:00:00"),
    ultima_descarga: instante(hoy, "21:00:00"),
    created_at: instante(hoy, "06:30:00"),
    updated_at: instante(hoy, "06:30:00"),
    tramos: [
      tramo({
        id: 1004,
        viaje_id: 103,
        tramo_numero: 1,
        ruta: "Ruta Cuatro",
        origen: "Patio León",
        destino: "Almacén Aguascalientes",
        estado: "pendiente",
        salida_patio: instante(hoy, "16:00:00"),
        cita_carga: instante(hoy, "17:00:00"),
        salida_carga: instante(hoy, "18:00:00"),
        descarga_programada: instante(hoy, "21:00:00"),
      }),
    ],
  };
}

/** Los conteos que devuelve `GET /api/v2/kpis/hoy` en las pruebas. */
export const RESUMEN_HOY = {
  total: 3,
  planificados: 1,
  en_curso: 2,
  completados: 0,
  cancelados: 0,
  activos: 3,
  en_curso_con_retraso: 1,
  completados_con_retraso: 0,
  activos_con_incidencias: 1,
} as const;

export const INCIDENCIAS_HOY = { total: 9, alta: 2, media: 4, baja: 3 } as const;

/** R4 y R8: los tres de Inicio y uno concluido. Las fechas de la operación
 * son fijas para poder comprobar la URL, el día y la hora local desde otra zona. */
export function viajesDeOperacion() {
  const fecha = "2026-12-15";
  const terminado: Viaje = {
    ...viajeEnCurso(fecha),
    id: 104,
    folio: "LB-31077",
    unidad_id: 14,
    economico: "LB-207",
    operador: "Carlos Rojas",
    estado: "completado",
    tramos_completados: 1,
    ultima_descarga: "2026-12-16T01:30:00Z",
    tramos: [
      tramo({
        id: 1005,
        viaje_id: 104,
        tramo_numero: 1,
        estado: "completado",
        origen: "León",
        destino: "Celaya",
        descarga_programada: null,
        descarga_real: "2026-12-16T01:42:00Z",
      }),
    ],
  };
  return [viajeDestacado(fecha), viajeEnCurso(fecha), viajePlanificado(fecha), terminado] as const;
}

function cumpleFiltros(viaje: Viaje, q: URLSearchParams): boolean {
  const clientes = q.get("clientes")?.split(",");
  if (clientes && !clientes.includes(String(viaje.cliente_id))) return false;
  const estado = q.get("estado");
  if (estado && viaje.estado !== estado) return false;
  if (q.get("solo_activos") === "true" && viaje.estado === "completado") return false;
  if (q.get("con_retraso") === "true" && !viaje.con_retraso) return false;
  if (q.get("con_incidencias") === "true" && !viaje.con_incidencias) return false;
  const desde = q.get("desde");
  if (desde && (viaje.fecha_fin ?? viaje.fecha_inicio) < desde) return false;
  const hasta = q.get("hasta");
  if (hasta && viaje.fecha_inicio > hasta) return false;
  const texto = q.get("q")?.trim().toLowerCase();
  if (texto) {
    const rutas = (viaje.tramos ?? []).flatMap((t) => [t.ruta, t.origen, t.lugar_carga, t.destino]);
    const campos = [viaje.folio, viaje.economico, viaje.operador, viaje.cliente_nombre, ...rutas];
    if (!campos.some((c) => (c ?? "").toLowerCase().includes(texto))) return false;
  }
  return true;
}

async function responder(route: Route, estado: number, cuerpo: unknown): Promise<void> {
  await route.fulfill({
    status: estado,
    contentType: "application/json",
    body: JSON.stringify(cuerpo),
  });
}

export interface NotificacionSintetica {
  id: number;
  cliente_id: number;
  cliente: string;
  creador: string | null;
  lote_fecha: string;
  total_viajes: number;
  viajes_nuevos: number;
  leida: boolean;
  fecha_viaje_desde: string;
  fecha_viaje_hasta: string;
  registrado_at: string;
}

interface Escenario {
  viajes?: readonly Viaje[];
  rol?: components["schemas"]["RolEfectivo"];
  /** R9: un viaje de la página anterior vuelve a salir al cambiar el orden. */
  repetirUltimo?: boolean;
  notificaciones?: {
    soloLectura?: boolean;
    lotes?: NotificacionSintetica[];
  };
}

/** Instala en `page` las respuestas sintéticas de `/api/v2/**`. */
export async function instalarApiSintetica(page: Page, escenario: Escenario = {}): Promise<void> {
  const hoy = hoyEnCdmx();
  // Cambiar esta hora en cada consulta simularía otra importación al recuperar el foco.
  const ultimoRefresco = new Date().toISOString();
  const dataset = escenario.viajes ?? [
    viajeDestacado(hoy),
    viajeEnCurso(hoy),
    viajePlanificado(hoy),
  ];
  const rol = escenario.rol ?? "monitorista";
  const soloLecturaNotif = escenario.notificaciones?.soloLectura ?? true;
  let lotesNotif: NotificacionSintetica[] = escenario.notificaciones?.lotes
    ? escenario.notificaciones.lotes.map((l) => ({ ...l }))
    : [
        {
          id: 501,
          cliente_id: 1,
          cliente: "Transportes del Norte",
          creador: "Carlos Ruiz",
          lote_fecha: hoy,
          total_viajes: 4,
          viajes_nuevos: 2,
          leida: false,
          fecha_viaje_desde: hoy,
          fecha_viaje_hasta: hoy,
          registrado_at: instante(hoy, "09:30:00"),
        },
        {
          id: 502,
          cliente_id: 2,
          cliente: "Logística Bajío",
          creador: "Ana Torres",
          lote_fecha: hoy,
          total_viajes: 2,
          viajes_nuevos: 0,
          leida: true,
          fecha_viaje_desde: hoy,
          fecha_viaje_hasta: hoy,
          registrado_at: instante(hoy, "08:15:00"),
        },
      ];

  const respuestaNotificaciones = () => ({
    notificaciones: lotesNotif,
    no_leidas: lotesNotif.filter((n) => !n.leida).length,
    solo_lectura: soloLecturaNotif,
  });

  await page.route("**/api/v2/**", async (route) => {
    const url = new URL(route.request().url());
    const ruta = url.pathname;
    const q = url.searchParams;

    if (ruta === "/api/v2/fase") {
      await responder(route, 200, {
        escritura_nativa: false,
        solo_lectura: true,
        ultimo_refresco: ultimoRefresco,
        atrasado: false,
      });
      return;
    }
    if (ruta === "/api/v2/salud") {
      await responder(route, 200, { estado: "ok", base: "ok" });
      return;
    }
    if (ruta === "/api/v2/auth/yo") {
      await responder(route, 200, {
        usuario: {
          nombre: "Ana Pérez",
          correo: "ana@example.com",
          rol,
          clientes: rol.startsWith("cliente_") ? [{ id: 2, nombre: "Logística Bajío" }] : [],
        },
      });
      return;
    }
    if (ruta === "/api/v2/incidencias" && q.get("origen") === "viaje" && q.get("limite") === "1") {
      if (rol.startsWith("cliente_")) {
        await responder(route, 403, { error: { code: "sin_permiso", message: "Sin permiso" } });
        return;
      }
      const activas = dataset
        .flatMap((viaje) => viaje.tramos ?? [])
        .flatMap((tramo) => tramo.incidencias)
        .filter((incidencia) => incidencia.estado !== "resuelta").length;
      await responder(route, 200, {
        incidencias: [],
        total: activas,
        activas,
        pagina: 1,
        limite: 1,
      });
      return;
    }
    if (ruta === "/api/v2/notificaciones/planificaciones") {
      if (rol.startsWith("cliente_")) {
        await responder(route, 403, { error: { code: "sin_permiso", message: "Sin permiso" } });
        return;
      }
      await responder(route, 200, respuestaNotificaciones());
      return;
    }
    if (ruta === "/api/v2/notificaciones/planificaciones/marcar-leida") {
      if (rol.startsWith("cliente_")) {
        await responder(route, 403, { error: { code: "sin_permiso", message: "Sin permiso" } });
        return;
      }
      if (soloLecturaNotif) {
        await responder(route, 503, {
          error: {
            code: "solo_lectura",
            message:
              "La aplicación está en modo solo lectura durante la convivencia. Las marcas de lectura se habilitarán tras el corte.",
          },
        });
        return;
      }
      const cuerpo = route.request().postDataJSON() as { id?: number } | null;
      const id = cuerpo?.id;
      if (typeof id === "number") {
        lotesNotif = lotesNotif.map((l) =>
          l.id === id ? { ...l, viajes_nuevos: 0, leida: true } : l,
        );
      }
      await responder(route, 200, respuestaNotificaciones());
      return;
    }
    if (ruta === "/api/v2/notificaciones/planificaciones/marcar-leidas") {
      if (rol.startsWith("cliente_")) {
        await responder(route, 403, { error: { code: "sin_permiso", message: "Sin permiso" } });
        return;
      }
      if (soloLecturaNotif) {
        await responder(route, 503, {
          error: {
            code: "solo_lectura",
            message:
              "La aplicación está en modo solo lectura durante la convivencia. Las marcas de lectura se habilitarán tras el corte.",
          },
        });
        return;
      }
      const cuerpo = route.request().postDataJSON() as { ids?: number[] } | null;
      const ids = new Set(Array.isArray(cuerpo?.ids) ? cuerpo.ids : []);
      lotesNotif = lotesNotif.map((l) =>
        ids.has(l.id) ? { ...l, viajes_nuevos: 0, leida: true } : l,
      );
      await responder(route, 200, respuestaNotificaciones());
      return;
    }
    if (ruta === "/api/v2/notificaciones/planificaciones/marcar-todas") {
      if (rol.startsWith("cliente_")) {
        await responder(route, 403, { error: { code: "sin_permiso", message: "Sin permiso" } });
        return;
      }
      if (soloLecturaNotif) {
        await responder(route, 503, {
          error: {
            code: "solo_lectura",
            message:
              "La aplicación está en modo solo lectura durante la convivencia. Las marcas de lectura se habilitarán tras el corte.",
          },
        });
        return;
      }
      lotesNotif = lotesNotif.map((l) => ({ ...l, viajes_nuevos: 0, leida: true }));
      await responder(route, 200, respuestaNotificaciones());
      return;
    }
    if (ruta === "/api/v2/kpis/hoy") {
      await responder(route, 200, {
        fecha: hoy,
        viajes: RESUMEN_HOY,
        tramos_en_curso: 2,
        incidencias: INCIDENCIAS_HOY,
      });
      return;
    }
    if (ruta === "/api/v2/bitacora") {
      if (rol.startsWith("cliente_")) {
        await responder(route, 403, { error: { code: "sin_permiso", message: "Sin permiso" } });
        return;
      }
      const eventosBase = [
        {
          id: 204,
          instante: instante(hoy, "12:30:00"),
          actor_id: 1,
          actor_nombre: "Ana Pérez",
          accion: "seguimiento",
          entidad: "tramo",
          entidad_id: 1001,
          cliente_id: 1,
          cliente_nombre: "Transportes del Norte",
          viaje_id: 101,
          folio: "TN-48291",
          tramo_numero: 2,
          antes: { descarga_real: null },
          despues: { descarga_real: instante(hoy, "12:30:00") },
          motivo: null,
          regla_proponente: "cita-en-riesgo",
        },
        {
          id: 203,
          instante: instante(hoy, "11:15:00"),
          actor_id: 2,
          actor_nombre: "Carlos Ruiz",
          accion: "nota_agregada",
          entidad: "viaje",
          entidad_id: 102,
          cliente_id: 2,
          cliente_nombre: "Logística Bajío",
          viaje_id: 102,
          folio: "LB-9012",
          tramo_numero: null,
          antes: null,
          despues: { texto: "Se confirmó acceso al andén 4 con el almacén." },
          motivo: null,
          regla_proponente: null,
        },
        {
          id: 202,
          instante: instante(hoy, "09:40:00"),
          actor_id: 1,
          actor_nombre: "Ana Pérez",
          accion: "cliente_creado",
          entidad: "cliente",
          entidad_id: 3,
          cliente_id: 3,
          cliente_nombre: "Carga Express",
          viaje_id: null,
          folio: null,
          tramo_numero: null,
          antes: null,
          despues: { nombre: "Carga Express" },
          motivo: "Alta de nuevo cliente",
          regla_proponente: null,
        },
      ];

      const desde = q.get("desde");
      const hasta = q.get("hasta");
      const folioQ = q.get("folio")?.trim().toLowerCase();
      const clienteQ = q.get("cliente") ? Number(q.get("cliente")) : undefined;
      const usuarioQ = q.get("usuario") ? Number(q.get("usuario")) : undefined;
      const tipoQ = q.get("tipo");

      const filtrados = eventosBase.filter((ev) => {
        const dia = ev.instante.slice(0, 10);
        if (desde && dia < desde) return false;
        if (hasta && dia > hasta) return false;
        if (folioQ && !(ev.folio ?? "").toLowerCase().includes(folioQ)) return false;
        if (clienteQ !== undefined && ev.cliente_id !== clienteQ) return false;
        if (usuarioQ !== undefined && ev.actor_id !== usuarioQ) return false;
        if (tipoQ && ev.accion !== tipoQ) return false;
        return true;
      });

      const limite = Number(q.get("limite") ?? 50);
      const pagina = Number(q.get("pagina") ?? 1);
      const inicio = (pagina - 1) * limite;
      const cuerpo: Record<string, unknown> = {
        eventos: filtrados.slice(inicio, inicio + limite),
        total: filtrados.length,
        pagina,
        limite,
      };
      if (q.get("incluir_facetas") === "true") {
        cuerpo.facetas = {
          clientes: [
            { id: 1, nombre: "Transportes del Norte" },
            { id: 2, nombre: "Logística Bajío" },
            { id: 3, nombre: "Carga Express" },
          ],
          usuarios: [
            { id: 1, nombre: "Ana Pérez" },
            { id: 2, nombre: "Carlos Ruiz" },
          ],
          tipos: ["seguimiento", "nota_agregada", "cliente_creado"],
        };
      }
      await responder(route, 200, cuerpo);
      return;
    }
    if (ruta === "/api/v2/viajes") {
      const filtrados = dataset.filter((viaje) => cumpleFiltros(viaje, q));
      const limite = Number(q.get("limite") ?? 50);
      const pagina = Number(q.get("pagina") ?? 1);
      const inicio = (pagina - 1) * limite;
      const sinTramos = q.get("con_tramos") === "false";
      const primero = escenario.repetirUltimo && pagina > 1 ? inicio - 1 : inicio;
      const viajes = filtrados.slice(primero, primero + limite).map((viaje) => {
        if (!sinTramos) return viaje;
        const copia = { ...viaje };
        delete copia.tramos;
        return copia;
      });
      const cuerpo: Record<string, unknown> = {
        viajes,
        total: filtrados.length,
        pagina,
        limite,
        orden: q.get("orden") ?? "reciente",
      };
      if (q.get("incluir_resumen") === "true") {
        cuerpo.resumen = {
          total: filtrados.length,
          planificados: filtrados.filter((v) => v.estado === "planificado").length,
          en_curso: filtrados.filter((v) => v.estado === "en_curso").length,
          completados: filtrados.filter((v) => v.estado === "completado").length,
          cancelados: filtrados.filter((v) => v.estado === "cancelado").length,
          activos: filtrados.filter((v) => v.estado === "planificado" || v.estado === "en_curso")
            .length,
          en_curso_con_retraso: filtrados.filter((v) => v.estado === "en_curso" && v.con_retraso)
            .length,
          completados_con_retraso: filtrados.filter(
            (v) => v.estado === "completado" && v.con_retraso,
          ).length,
          activos_con_incidencias: filtrados.filter(
            (v) => (v.estado === "planificado" || v.estado === "en_curso") && v.con_incidencias,
          ).length,
        };
      }
      await responder(route, 200, cuerpo);
      return;
    }
    const detalle = /^\/api\/v2\/viajes\/(\d+)$/.exec(ruta);
    if (detalle) {
      const viaje = dataset.find((v) => v.id === Number(detalle[1]));
      if (viaje) {
        await responder(route, 200, { viaje });
      } else {
        await responder(route, 404, {
          error: { code: "no_encontrado", message: "No encontramos ese viaje." },
        });
      }
      return;
    }
    await responder(route, 404, {
      error: { code: "no_encontrado", message: "No existe esa ruta." },
    });
  });
}
