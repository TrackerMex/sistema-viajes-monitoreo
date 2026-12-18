// @vitest-environment happy-dom
import { act, fireEvent, screen, within } from "@testing-library/react";
import { falso } from "../auth/prueba/clerk-falso";
import { beforeEach, expect, it, vi } from "vitest";
import {
  YO,
  montar,
  respuestas,
  rutasPedidas,
  usarEntornoDePrueba,
  yo,
} from "../auth/prueba/entorno";
import type { Viaje, Tramo } from "../dominio/viajes";
vi.mock("@clerk/react", async () => (await import("../auth/prueba/clerk-falso")).moduloFalso);
usarEntornoDePrueba();

const tiempo = "2026-12-17T05:50:00Z";
const fase = "/api/v2/fase";
const mensajes = "/api/v2/notificaciones/mensajes";
beforeEach(() => {
  vi.setSystemTime(new Date(tiempo));
  respuestas.set(mensajes, {
    estado: 200,
    cuerpo: { conversaciones: [], no_leidos: 0, solo_lectura: true },
  });
  respuestas.set(fase, {
    estado: 200,
    cuerpo: {
      escritura_nativa: false,
      solo_lectura: true,
      ultimo_refresco: tiempo,
      atrasado: false,
    },
  });
});
const lista = "/api/v2/viajes?con_tramos=true&limite=50&pagina=1";
const conversacion = (id: number) => `/api/v2/viajes/${id}/mensajes?limite=50`;
function responderConversacion(id: number) {
  respuestas.set(conversacion(id), {
    estado: 200,
    cuerpo: { mensajes: [], total: 0, pagina: 1, limite: 100 },
  });
}
function tramo(numero: number, viaje: number): Tramo {
  return {
    id: numero + viaje,
    viaje_id: viaje,
    tramo_numero: numero,
    origen: "Origen",
    destino: "Destino " + numero,
    created_at: tiempo,
    updated_at: tiempo,
    estado: numero === 1 ? "en_curso" : "pendiente",
    requiere_regreso_origen: false,
    es_favorito: false,
    es_ruta_frecuente: false,
    veces_usada: 0,
    con_retraso: false,
    operador_monitoreo: "GEO-04",
    instrucciones: "Usa el andén " + numero,
    descarga_programada: tiempo,
    incidencias: [
      {
        tipo: "Aviso " + numero,
        estado: "abierta",
        severidad: "alta",
        fecha: tiempo,
        notas: "Nota privada",
        direccion: "Domicilio interno",
      },
    ],
  };
}
function viaje(id: number, folio: string): Viaje {
  return {
    id,
    folio,
    cliente_nombre: "Transportes Uno",
    cliente_id: 1,
    unidad_id: 3,
    operador: "Ana López",
    economico: "TN-1",
    tramos: [tramo(1, id), tramo(2, id)],
    total_tramos: 2,
    tramos_completados: 0,
    fecha_inicio: "2026-12-16",
    es_multi_dia: false,
    con_retraso: false,
    con_incidencias: true,
    created_at: tiempo,
    updated_at: tiempo,
    estado: "en_curso",
  };
}

it("R2 R6 R8 R9 R11 al cambiar de viaje restablece el tramo activo y oculta datos internos", async () => {
  respuestas.set(YO, yo("cliente_editor"));
  respuestas.set(lista, {
    estado: 200,
    cuerpo: { viajes: [viaje(907155, "Norte"), viaje(907168, "Sur")], total: 2 },
  });
  responderConversacion(907155);
  responderConversacion(907168);
  const { router } = montar("/mis-viajes?viaje=907155&tramo=2");
  await screen.findByText("Usa el andén 2", {}, { timeout: 4000 });
  expect(document.body.textContent).toContain("Aviso 2");
  expect(document.body.textContent).not.toMatch(
    /GEO-04|Domicilio interno|Nota privada|907155|907168|Aviso 1/,
  );
  const cola = within(screen.getByRole("region", { name: "Viajes de la empresa" }));
  fireEvent.click(cola.getByRole("button", { name: /Sur/ }));
  await screen.findByText("Usa el andén 1");
  expect(router.state.location.searchStr).toBe("?viaje=907168");
  expect(document.body.textContent).toContain("Aviso 1");
  expect(document.body.textContent).not.toContain("Aviso 2");
  expect(rutasPedidas().sort()).toEqual(
    [
      YO,
      lista,
      fase,
      mensajes,
      conversacion(907155),
      conversacion(907168),
      "/api/v2/viajes/907155/mapa",
      "/api/v2/viajes/907168/mapa",
    ].sort(),
  );
});

it("R1 R4 R13 los filtros externos no amplían la consulta de un cliente", async () => {
  respuestas.set(YO, yo("cliente_lector"));
  respuestas.set(lista, { estado: 200, cuerpo: { viajes: [], total: 0 } });
  montar("/mis-viajes?clientes=2&cliente_id=2&filtro=activos&desde=2020-01-01&monitorista=GEO-03");
  await screen.findByText(
    "No tienes viajes programados todavía. Cuando se registre uno para tu empresa, aparecerá aquí.",
  );
  expect(rutasPedidas().sort()).toEqual([YO, lista, fase, mensajes].sort());
});

it("R1 R2 al cambiar la sesión de Clerk no reaprovecha los viajes ni la empresa anterior", async () => {
  respuestas.set(YO, yo("cliente_lector"));
  respuestas.set(lista, { estado: 200, cuerpo: { viajes: [viaje(101, "PRIMERO")], total: 1 } });
  responderConversacion(101);
  montar("/mis-viajes");
  await screen.findByRole("region", { name: "Resumen del viaje" }, { timeout: 4000 });
  expect(document.body.textContent).toContain("PRIMERO");
  respuestas.set(YO, {
    estado: 200,
    cuerpo: {
      usuario: {
        nombre: "José",
        correo: "jose@example.com",
        rol: "cliente_editor",
        clientes: [{ id: 7, nombre: "Transporte Sur" }],
      },
    },
  });
  respuestas.set(lista, {
    estado: 200,
    cuerpo: {
      viajes: [{ ...viaje(202, "SEGUNDO"), cliente_id: 7, cliente_nombre: "Transporte Sur" }],
      total: 1,
    },
  });
  respuestas.set(mensajes, {
    estado: 200,
    cuerpo: { conversaciones: [], no_leidos: 0, solo_lectura: true },
  });
  responderConversacion(202);
  respuestas.set(fase, {
    estado: 200,
    cuerpo: { escritura_nativa: true, solo_lectura: false, ultimo_refresco: null, atrasado: false },
  });
  await screen.findByText(/Solo lectura. Datos/);
  act(() => falso.poner({ sessionId: "sess_prueba_2" }));
  expect(document.body.textContent).not.toContain("PRIMERO");
  await screen.findByText("Transporte Sur");
  await screen.findByText("SEGUNDO");
  expect(document.body.textContent).not.toContain("Transportes Uno");
  expect(screen.queryByText(/Solo lectura. Datos/)).toBeNull();
  const rutas = rutasPedidas();
  expect(rutas.slice(0, 6).sort()).toEqual(
    [YO, lista, fase, mensajes, conversacion(101), "/api/v2/viajes/101/mapa"].sort(),
  );
  expect(rutas.slice(6).sort()).toEqual(
    [YO, lista, fase, mensajes, conversacion(202), "/api/v2/viajes/202/mapa"].sort(),
  );
});
