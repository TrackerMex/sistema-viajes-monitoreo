// @vitest-environment happy-dom
// R7–R10, R15 y R16 (vista pública): sin sesión, con el mapa todavía
// ausente («Vacio» de R10) y cada estado diciendo qué pasó.
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { Tramo, Viaje } from "../lib/dominio/viajes";
import { ResumenMisViajes } from "../lib/ui/ResumenMisViajes";
import { VistaPublica } from "../lib/ui/VistaPublica";

vi.mock("../lib/ui/MapaTracker", async () => {
  const { createElement: h } = await import("react");
  interface MarcadorStub {
    id: string | number;
    economico: string;
    estadoTexto: string;
  }
  const Mapa = (props: {
    marcadores?: MarcadorStub[] | undefined;
    etiqueta?: string | undefined;
    estados?: readonly string[] | undefined;
  }) =>
    h(
      "section",
      { "aria-label": props.etiqueta ?? "Mapa" },
      h(
        "ul",
        { "aria-label": "Leyenda del mapa" },
        (
          [
            ["ok", "En tiempo"],
            ["riesgo", "En riesgo"],
            ["retraso", "Con retraso"],
            ["detenido", "Detenido"],
            ["neutro", "Sin GPS"],
          ] as readonly (readonly [string, string])[]
        )
          .filter(([tono]) => !props.estados || props.estados.includes(tono))
          .map(([, texto]) => h("li", { key: texto }, texto)),
      ),
      h(
        "ul",
        null,
        (props.marcadores ?? []).map((m) =>
          h("li", { key: String(m.id) }, `${m.economico} · ${m.estadoTexto}`),
        ),
      ),
    );
  return { default: Mapa, MapaTracker: Mapa, LEYENDA_MAPA: [] };
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

const TOKEN = "aBcD0123".repeat(5) + "xYz";

const VIAJE = {
  folio: "TN-48340",
  economico: "101",
  estado: "en_curso",
  con_retraso: true,
  mostrar_mapa: true,
  tramo_en_curso: 1,
  operador: null,
  tramos: [
    {
      tramo_numero: 1,
      ruta: "León → Querétaro",
      origen: "Patio León",
      lugar_carga: "Planta Silao",
      destino: "Patio Querétaro",
      horarios: {
        salida_patio: "2026-12-16T08:40:00-06:00",
        cita_carga: "2026-12-16T09:00:00-06:00",
        salida_carga: "2026-12-16T10:00:00-06:00",
        descarga_programada: "2026-12-16T18:00:00-06:00",
        salida_patio_real: "2026-12-16T08:52:00-06:00",
        cita_carga_real: null,
        salida_carga_real: null,
        descarga_real: null,
        requiere_regreso_origen: false,
        regreso_origen_programado: null,
        regreso_origen_real: null,
        diferencia_descarga_minutos: null,
      },
    },
  ],
};

const MAPA_PUBLICO = {
  geocodificado: true,
  aviso_ruta: null,
  gps: { lat: 21.1236, lng: -101.6821, ts: "2026-12-16T14:28:00-06:00" },
  eta: "2026-12-16T17:10:00-06:00",
  km_restantes: 184.2,
  avance_pct: 64,
  paradas: [
    { tipo: "origen", etiqueta: "Patio León", lat: 21.1167, lng: -101.6833 },
    { tipo: "destino", etiqueta: "Patio Querétaro", lat: 20.5888, lng: -100.3899 },
  ],
};

function respuesta(estado: number, cuerpo: unknown, cabeceras: Record<string, string> = {}) {
  return new Response(JSON.stringify(cuerpo), {
    status: estado,
    headers: { "Content-Type": "application/json", ...cabeceras },
  });
}

describe("R7–R10: vista pública del enlace", () => {
  it("R7/R10: con horarios muestra folio, económico, estado, el Vacio del mapa y la tabla programado vs. real", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async () => respuesta(200, VIAJE)),
    );
    render(<VistaPublica token={TOKEN} />);
    expect(await screen.findByText(/TN-48340/)).toBeTruthy();
    expect(screen.getByText(/101/)).toBeTruthy();
    expect(screen.getByText("El mapa en vivo todavía no está disponible.")).toBeTruthy();
    expect(await screen.findByText("Programado vs. real")).toBeTruthy();
    expect((await screen.findAllByText(/09:00/)).length).toBeGreaterThan(0);
    // R10 (correccion-4/H2): a la derecha del folio va la Cita de carga
    // del tramo en curso (09:00, no la de descarga).
    expect(screen.getByText("Cita")).toBeTruthy();
    expect(document.body.textContent).not.toContain("Patio León → Patio Querétaro · 101");
    expect(document.title).toBe("Seguimiento del viaje");
    expect(document.querySelector('meta[name="robots"]')?.getAttribute("content")).toBe(
      "noindex, nofollow",
    );
    expect(document.querySelector('meta[name="referrer"]')?.getAttribute("content")).toBe(
      "no-referrer",
    );
  });

  it("R7/R10: un regreso a origen que ya ocurrió muestra su hora real y su diferencia", async () => {
    const [tramo] = VIAJE.tramos;
    const conRegreso = {
      ...VIAJE,
      tramos: [
        {
          ...tramo,
          horarios: {
            ...tramo!.horarios,
            requiere_regreso_origen: true,
            regreso_origen_programado: "2026-12-16T20:00:00-06:00",
            regreso_origen_real: "2026-12-16T20:25:00-06:00",
          },
        },
      ],
    };
    vi.stubGlobal(
      "fetch",
      vi.fn(async () => respuesta(200, conRegreso)),
    );
    render(<VistaPublica token={TOKEN} />);
    // La vista pública trae también la versión apilada (R10): la fila de la
    // tabla clásica se busca dentro de la tabla.
    const tabla = await screen.findByRole("table", { name: "Horarios por hito" });
    const fila = within(tabla).getByText("Regreso a origen").closest("tr");
    expect(fila?.textContent).toContain("20:00");
    expect(fila?.textContent).toContain("20:25");
    expect(fila?.textContent).toContain("+25 min");
    expect(fila?.textContent).not.toContain("—");
  });

  it("R7: sin permiso de horarios no hay tabla y el operador no se muestra", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async () =>
        respuesta(200, {
          ...VIAJE,
          operador: null,
          tramos: VIAJE.tramos.map(({ horarios: _h, ...tramo }) => tramo),
        }),
      ),
    );
    render(<VistaPublica token={TOKEN} />);
    expect(await screen.findByText(/TN-48340/)).toBeTruthy();
    expect(screen.queryByText("Programado vs. real")).toBeNull();
    expect(screen.queryByText("Juan Pérez")).toBeNull();
    expect((await screen.findAllByText(/Patio León → Patio Querétaro/)).length).toBeGreaterThan(0);
    // R7 (correccion-4/H2): sin horarios, cada tramo muestra también el
    // lugar de carga entre origen y destino.
    expect(screen.getByText(/Planta Silao/)).toBeTruthy();
  });

  it("correccion-4/H2: ruta, Cita y estado salen del tramo en curso, no del primero", async () => {
    const viajeDosTramos = {
      ...VIAJE,
      con_retraso: false,
      tramo_en_curso: 2,
      tramos: [
        {
          ...VIAJE.tramos[0],
          tramo_numero: 1,
          origen: "Patio León",
          destino: "Patio Querétaro",
          horarios: {
            ...VIAJE.tramos[0]!.horarios,
            cita_carga: "2026-12-16T07:00:00-06:00",
            salida_patio_real: "2026-12-16T06:10:00-06:00",
            descarga_real: "2026-12-16T12:00:00-06:00",
          },
        },
        {
          ...VIAJE.tramos[0],
          tramo_numero: 2,
          origen: "Patio Querétaro",
          lugar_carga: "Planta Celaya",
          destino: "Bodega Toluca",
          horarios: {
            ...VIAJE.tramos[0]!.horarios,
            cita_carga: "2026-12-16T15:30:00-06:00",
            salida_patio_real: "2026-12-16T14:05:00-06:00",
            descarga_real: null,
          },
        },
      ],
    };
    vi.stubGlobal(
      "fetch",
      vi.fn(async () => respuesta(200, viajeDosTramos)),
    );
    render(<VistaPublica token={TOKEN} />);
    // El encabezado es la ruta del tramo en curso (2), no la del primero.
    expect(
      await screen.findByRole("heading", { name: "Patio Querétaro → Bodega Toluca" }),
    ).toBeTruthy();
    // Y su Cita (15:30) va a la derecha del folio.
    expect(screen.getByText("Cita")).toBeTruthy();
    expect((await screen.findAllByText(/15:30/)).length).toBeGreaterThan(0);
    expect(screen.queryByText(/07:00/)).toBeNull();
  });

  it("R16: el 404 muestra el Vacio de enlace vencido sin prometer otro", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async () =>
        respuesta(404, {
          error: { code: "no_encontrado", message: "Este enlace venció o no está disponible." },
        }),
      ),
    );
    render(<VistaPublica token={TOKEN} />);
    expect(await screen.findByText("Este enlace venció o no está disponible.")).toBeTruthy();
  });

  it("R9/R16: el 429 dice cuánto esperar y el error de red ofrece reintentar", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async () => respuesta(429, {}, { "Retry-After": "42" })),
    );
    const { unmount } = render(<VistaPublica token={TOKEN} />);
    expect(await screen.findByText(/Espera un minuto y vuelve a intentarlo\./i)).toBeTruthy();
    // detalles-4/2: el aviso dice solo esa frase (R9); el tiempo que falta
    // lo dice el botón, deshabilitado desde la respuesta.
    await waitFor(() =>
      expect(screen.getByRole("alert").textContent?.trim()).toBe(
        "Espera un minuto y vuelve a intentarlo.",
      ),
    );
    await waitFor(() =>
      expect(
        (screen.getByRole("button", { name: /^Reintentar en \d+ s$/ }) as HTMLButtonElement)
          .disabled,
      ).toBe(true),
    );
    unmount();

    vi.stubGlobal(
      "fetch",
      vi.fn(async () => {
        throw new TypeError("red caída");
      }),
    );
    render(<VistaPublica token={TOKEN} />);
    expect(await screen.findByText(/No se pudo cargar el seguimiento/)).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Reintentar" }));
    await waitFor(() => {
      expect(screen.getByText(/No se pudo cargar el seguimiento/)).toBeTruthy();
    });
  });

  it("correccion-4/H3: ante un 429 «Reintentar» se habilita al terminar la espera y dice cuánto falta", async () => {
    vi.useFakeTimers();
    const pedir = vi.fn(async () => respuesta(429, {}, { "Retry-After": "42" }));
    vi.stubGlobal("fetch", pedir);
    render(<VistaPublica token={TOKEN} />);
    // La primera respuesta llega (microtareas, sin avanzar el reloj) y la
    // espera empieza en 42.
    for (let i = 0; i < 10 && !document.body.textContent?.includes("Reintentar en 42 s"); i++) {
      await act(async () => {
        await Promise.resolve();
      });
    }
    // detalles-4/2: sin avanzar el reloj, el botón ya nace deshabilitado
    // con la cuenta completa (sale de la respuesta, no de un efecto
    // posterior) y el aviso no repite el tiempo.
    expect(document.body.textContent).toContain("Reintentar en 42 s");
    expect(screen.getByRole("alert").textContent?.trim()).toBe(
      "Espera un minuto y vuelve a intentarlo.",
    );
    const boton = screen.getByRole("button", { name: /Reintentar/ }) as HTMLButtonElement;
    expect(boton.disabled).toBe(true);
    fireEvent.click(boton);
    expect(pedir).toHaveBeenCalledTimes(1);
    // A mitad de la espera dice cuánto falta y sigue deshabilitado.
    await act(async () => {
      vi.advanceTimersByTime(20_000);
    });
    expect(document.body.textContent).toContain("Reintentar en 22 s");
    expect((screen.getByRole("button", { name: /Reintentar/ }) as HTMLButtonElement).disabled).toBe(
      true,
    );
    // Al terminar la espera se habilita; pulsar dos veces dispara una sola petición.
    await act(async () => {
      vi.advanceTimersByTime(22_000);
    });
    const habilitado = screen.getByRole("button", { name: "Reintentar" }) as HTMLButtonElement;
    expect(habilitado.disabled).toBe(false);
    // Al terminar, el aviso sigue diciendo solo la frase de R9 (nada de
    // «en 0 segundos»).
    expect(screen.getByRole("alert").textContent?.trim()).toBe(
      "Espera un minuto y vuelve a intentarlo.",
    );
    expect(document.body.textContent).not.toContain("0 segundos");
    fireEvent.click(habilitado);
    fireEvent.click(habilitado);
    // Al reintentar se ve la carga y solo hubo una petición nueva.
    expect(screen.getByText("Cargando el seguimiento")).toBeTruthy();
    expect(pedir).toHaveBeenCalledTimes(2);
  });

  it("correccion-4/H3: al reintentar tras un error de red se ve la carga y dos pulsaciones son una petición", async () => {
    let resolver: ((valor: Response) => void) | null = null;
    const pedir = vi
      .fn()
      .mockRejectedValueOnce(new TypeError("red caída"))
      .mockImplementationOnce(
        () =>
          new Promise<Response>((resolve) => {
            resolver = resolve;
          }),
      );
    vi.stubGlobal("fetch", pedir);
    render(<VistaPublica token={TOKEN} />);
    expect(await screen.findByText(/No se pudo cargar el seguimiento/)).toBeTruthy();
    const boton = screen.getByRole("button", { name: "Reintentar" });
    fireEvent.click(boton);
    fireEvent.click(boton);
    expect(screen.getByText("Cargando el seguimiento")).toBeTruthy();
    expect(pedir).toHaveBeenCalledTimes(2);
    await act(async () => {
      resolver?.(respuesta(200, VIAJE));
    });
    expect(await screen.findByText("Programado vs. real")).toBeTruthy();
  });

  it("correccion-4/H3: un token con formato inválido muestra el aviso del 404 sin llamar a la API", async () => {
    const pedir = vi.fn(async () => respuesta(200, VIAJE));
    vi.stubGlobal("fetch", pedir);
    render(<VistaPublica token="abc" />);
    expect(await screen.findByText("Este enlace venció o no está disponible.")).toBeTruthy();
    expect(pedir).not.toHaveBeenCalled();
  });

  it("R12: con mostrar_mapa y viaje en curso el mapa se ve con leyenda y ETA, sin «Sin GPS» visible", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async () => respuesta(200, { ...VIAJE, mapa: MAPA_PUBLICO })),
    );
    render(<VistaPublica token={TOKEN} />);
    const mapa = await screen.findByRole("region", { name: "Mapa del viaje" });
    expect(await within(mapa).findByText("En tiempo")).toBeTruthy();
    expect(mapa.textContent).toContain("101");
    expect(screen.getByText(/ETA/)).toBeTruthy();
    expect(document.body.textContent).toContain("184.2 km restantes");
    // La leyenda pública no enseña «Sin GPS» (prop sinEstadoSinGps).
    expect(screen.queryByText("Sin GPS")).toBeNull();
    expect(screen.queryByText("El mapa en vivo todavía no está disponible.")).toBeNull();
  });

  it("R12: la ETA deja de llevar la fecha al cambiar el día, sin recargar la página", async () => {
    vi.useFakeTimers();
    vi.setSystemTime(new Date("2026-12-16T23:59:30-06:00"));
    const mapa = { ...MAPA_PUBLICO, eta: "2026-12-17T01:10:00-06:00" };
    vi.stubGlobal(
      "fetch",
      vi.fn(async () => respuesta(200, { ...VIAJE, mapa })),
    );
    render(<VistaPublica token={TOKEN} />);
    for (let i = 0; i < 10 && !document.body.textContent?.includes("ETA"); i++) {
      await act(async () => {
        await Promise.resolve();
      });
    }
    expect(document.body.textContent).toMatch(/ETA .+ 01:10/);
    await act(async () => {
      vi.advanceTimersByTime(30_000);
    });
    expect(document.body.textContent).toMatch(/ETA 01:10/);
  });

  it("R12 (4d/4): el aviso_ruta del contrato público se muestra y el mapa sigue con la posición", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async () =>
        respuesta(200, {
          ...VIAJE,
          mapa: {
            ...MAPA_PUBLICO,
            geocodificado: false,
            aviso_ruta: "Falta georreferenciar esta ruta personalizada.",
          },
        }),
      ),
    );
    render(<VistaPublica token={TOKEN} />);
    expect(await screen.findByText("Falta georreferenciar esta ruta personalizada.")).toBeTruthy();
    expect(screen.getByRole("region", { name: "Mapa del viaje" })).toBeTruthy();
  });

  it("R12 (4d/7): aunque la respuesta trajera velocidad o detenido, la pantalla pública no los usa", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async () =>
        respuesta(200, {
          ...VIAJE,
          mapa: {
            ...MAPA_PUBLICO,
            gps: { ...MAPA_PUBLICO.gps, velocidad: 88, rumbo: 200, detenido: true },
          },
        }),
      ),
    );
    render(<VistaPublica token={TOKEN} />);
    await screen.findByRole("region", { name: "Mapa del viaje" });
    expect(await screen.findByText(/101 · Con retraso/)).toBeTruthy();
    expect(screen.queryByText(/km\/h/)).toBeNull();
    expect(screen.queryByText("Detenido")).toBeNull();
    expect(screen.queryByText("88")).toBeNull();
  });

  it("R12: sin mostrar_mapa o sin viaje en curso el mapa no se dibuja aunque venga el dato", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async () => respuesta(200, { ...VIAJE, mostrar_mapa: false, mapa: MAPA_PUBLICO })),
    );
    const vista = render(<VistaPublica token={TOKEN} />);
    expect(await screen.findByText(/TN-48340/)).toBeTruthy();
    expect(screen.queryByRole("region", { name: "Mapa del viaje" })).toBeNull();
    expect(screen.queryByText("El mapa en vivo todavía no está disponible.")).toBeNull();
    vista.unmount();
    vi.stubGlobal(
      "fetch",
      vi.fn(async () => respuesta(200, { ...VIAJE, estado: "completado", mapa: MAPA_PUBLICO })),
    );
    render(<VistaPublica token={TOKEN} />);
    expect(await screen.findByText(/TN-48340/)).toBeTruthy();
    expect(screen.queryByRole("region", { name: "Mapa del viaje" })).toBeNull();
  });

  it("R10 (enmienda tras la revisión): el mismo viaje en curso y sin retraso dice «Sin GPS» en Mis viajes y «En tiempo» en la vista pública, que nunca dice «Sin GPS»", async () => {
    // El mismo viaje: en_curso, sin retraso, tramo con salida de patio real
    // y sin descarga real, sin ningún último reporte GPS en ninguno de los
    // dos lados (ninguna pantalla lo pasa a estadoViaje).
    const tramoResumen: Tramo = {
      id: 1001,
      viaje_id: 101,
      tramo_numero: 1,
      ruta: "León → Querétaro",
      origen: "Patio León",
      lugar_carga: "Planta Silao",
      destino: "Patio Querétaro",
      operador_monitoreo: "GEO-02",
      estado: "en_curso",
      con_retraso: false,
      es_favorito: false,
      es_ruta_frecuente: false,
      requiere_regreso_origen: false,
      veces_usada: 0,
      incidencias: [],
      salida_patio: "2026-12-16T08:40:00-06:00",
      cita_carga: "2026-12-16T09:00:00-06:00",
      salida_carga: "2026-12-16T10:00:00-06:00",
      descarga_programada: "2026-12-16T18:00:00-06:00",
      salida_patio_real: "2026-12-16T08:52:00-06:00",
      cita_carga_real: null,
      salida_carga_real: null,
      descarga_real: null,
      regreso_origen_programado: null,
      regreso_origen_real: null,
      created_at: "2026-12-16T06:00:00-06:00",
      updated_at: "2026-12-16T06:00:00-06:00",
    };
    const viajeResumen: Viaje = {
      id: 101,
      folio: "TN-48340",
      cliente_id: 1,
      cliente_nombre: "Transportes del Norte",
      unidad_id: 11,
      economico: "101",
      operador: "Juan Pérez",
      estado: "en_curso",
      con_retraso: false,
      con_incidencias: false,
      es_multi_dia: false,
      fecha_inicio: "2026-12-16",
      fecha_fin: "2026-12-16",
      total_tramos: 1,
      tramos_completados: 0,
      created_at: "2026-12-16T06:00:00-06:00",
      updated_at: "2026-12-16T06:00:00-06:00",
      tramos: [tramoResumen],
    };
    const resumen = render(
      <ResumenMisViajes viaje={viajeResumen} ahora={new Date("2026-12-16T12:00:00-06:00")} />,
    );
    const textoMisViajes = screen.getByText("Sin GPS").textContent?.trim();
    expect(textoMisViajes).toBe("Sin GPS");
    resumen.unmount();

    vi.stubGlobal(
      "fetch",
      vi.fn(async () => respuesta(200, { ...VIAJE, con_retraso: false })),
    );
    render(<VistaPublica token={TOKEN} />);
    // R10 enmendado tras la revisión (hallazgo 13): quien recibe el enlace no
    // puede hacer nada con el dato de GPS; el chip dice «En tiempo», como el marcador. Mis viajes
    // (arriba) conserva «Sin GPS» para monitoreo/cliente con sesión.
    const textoPublica = (await screen.findByText("En tiempo")).textContent?.trim();
    expect(textoPublica).toBe("En tiempo");
    expect(screen.queryByText("Sin GPS")).toBeNull();
  });

  it("R15: tras «Reintentar» con éxito, el foco va al encabezado del viaje y no a body", async () => {
    const pedir = vi
      .fn()
      .mockRejectedValueOnce(new TypeError("red caída"))
      .mockResolvedValue(respuesta(200, VIAJE));
    vi.stubGlobal("fetch", pedir);
    render(<VistaPublica token={TOKEN} />);
    const boton = await screen.findByRole("button", { name: "Reintentar" });
    fireEvent.click(boton);
    const encabezado = await screen.findByRole("heading", {
      name: "Patio León → Patio Querétaro",
    });
    await waitFor(() => expect(document.activeElement).toBe(encabezado));
  });

  it("R10: sin el permiso mostrar_mapa no se dibuja el espacio del mapa ni su texto", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async () => respuesta(200, { ...VIAJE, mostrar_mapa: false })),
    );
    render(<VistaPublica token={TOKEN} />);
    expect(await screen.findByText("Programado vs. real")).toBeTruthy();
    expect(screen.queryByText("El mapa en vivo todavía no está disponible.")).toBeNull();
    expect(document.body.textContent).not.toContain("mapa");
  });

  it("R7/R10: el encabezado y la Cita salen de tramo_en_curso del contrato, no de lo inferido de los horarios", async () => {
    const viajeDosTramos = {
      ...VIAJE,
      mostrar_mapa: true,
      // El servidor dice que el tramo en curso es el 2, aunque los horarios
      // reales harían inferir el 1 (tiene salida de patio real y sin descarga).
      tramo_en_curso: 2,
      tramos: [
        {
          ...VIAJE.tramos[0],
          tramo_numero: 1,
          origen: "Patio León",
          destino: "Patio Querétaro",
          horarios: {
            ...VIAJE.tramos[0]!.horarios,
            cita_carga: "2026-12-16T07:00:00-06:00",
            salida_patio_real: "2026-12-16T06:10:00-06:00",
            descarga_real: null,
          },
        },
        {
          ...VIAJE.tramos[0],
          tramo_numero: 2,
          origen: "Patio Querétaro",
          lugar_carga: "Planta Celaya",
          destino: "Bodega Toluca",
          horarios: {
            ...VIAJE.tramos[0]!.horarios,
            cita_carga: "2026-12-16T15:30:00-06:00",
            salida_patio_real: null,
            descarga_real: null,
          },
        },
      ],
    };
    vi.stubGlobal(
      "fetch",
      vi.fn(async () => respuesta(200, viajeDosTramos)),
    );
    render(<VistaPublica token={TOKEN} />);
    expect(
      await screen.findByRole("heading", { name: "Patio Querétaro → Bodega Toluca" }),
    ).toBeTruthy();
    expect((await screen.findAllByText(/15:30/)).length).toBeGreaterThan(0);
  });

  it("R10: en celular los horarios se ofrecen apilados, sin desplazar hacia los lados", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async () => respuesta(200, VIAJE)),
    );
    render(<VistaPublica token={TOKEN} />);
    expect(await screen.findByText("Programado vs. real")).toBeTruthy();
    const apilada = screen.getByLabelText("Programado, real y diferencia por hito");
    expect(apilada.textContent).toContain("Salida de patio");
    expect(apilada.textContent).toContain("Programado");
    expect(apilada.textContent).toContain("Real");
    expect(apilada.textContent).toContain("Diferencia");
  });
});

describe("detalles D y F: tramo en curso y encabezado de nivel 1", () => {
  it("D: la tabla pública abre en el tramo en curso del contrato, no en el inferido de los horarios", async () => {
    const dosTramos = {
      ...VIAJE,
      tramo_en_curso: 2,
      tramos: [
        {
          ...VIAJE.tramos[0],
          tramo_numero: 1,
          origen: "Patio León",
          destino: "Patio Querétaro",
          horarios: {
            ...VIAJE.tramos[0]!.horarios,
            salida_patio_real: "2026-12-16T06:10:00-06:00",
            descarga_real: null,
          },
        },
        {
          ...VIAJE.tramos[0],
          tramo_numero: 2,
          origen: "Patio Querétaro",
          destino: "Bodega Toluca",
          horarios: {
            ...VIAJE.tramos[0]!.horarios,
            salida_patio_real: null,
            cita_carga: "2026-12-16T15:30:00-06:00",
          },
        },
      ],
    };
    vi.stubGlobal(
      "fetch",
      vi.fn(async () => respuesta(200, dosTramos)),
    );
    render(<VistaPublica token={TOKEN} />);
    expect(await screen.findByText("Programado vs. real")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Tramo 2" }).getAttribute("aria-pressed")).toBe(
      "true",
    );
    expect(screen.getByRole("button", { name: "Tramo 1" }).getAttribute("aria-pressed")).toBe(
      "false",
    );
  });

  it("F: las páginas de 404, 429 y 503 tienen encabezado de nivel 1", async () => {
    const casos = [
      [
        404,
        { error: { code: "no_encontrado", message: "Este enlace venció o no está disponible." } },
        {},
      ],
      [
        429,
        { error: { code: "limite", message: "Espera un minuto y vuelve a intentarlo." } },
        { "Retry-After": "30" },
      ],
      [503, { error: { code: "base_no_disponible", message: "La base no respondió." } }, {}],
    ] as const;
    for (const [estado, cuerpo, cabeceras] of casos) {
      vi.stubGlobal(
        "fetch",
        vi.fn(async () => respuesta(estado, cuerpo, { ...cabeceras })),
      );
      const { unmount } = render(<VistaPublica token={TOKEN} />);
      expect(
        await screen.findByRole("heading", { level: 1 }),
        `el estado ${estado} no tiene encabezado de nivel 1`,
      ).toBeTruthy();
      unmount();
    }
  });
});
