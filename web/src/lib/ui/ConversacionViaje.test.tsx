// @vitest-environment happy-dom
// Conversación del viaje (migracion-mensajes-viaje, R10 y estados de R13).
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ReactNode } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { ClienteApi } from "../auth/api";
import { SesionActiva } from "../auth/estado";
import { ErrorDeApi } from "../api/cliente";
import { ConversacionViaje } from "./ConversacionViaje";
import { Confirmaciones } from "./Toast";

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  vi.useRealTimers();
});

interface MensajeFake {
  id: number;
  viaje_id: number;
  autor_nombre: string;
  origen: "monitoreo" | "cliente" | "regla";
  cuerpo: string;
  regla_proponente: string | null;
  created_at: string;
}

const ENVIADO = "2026-12-16T18:30:00-06:00";

function mensaje(parcial: Partial<MensajeFake> = {}): MensajeFake {
  return {
    id: 1,
    viaje_id: 102,
    autor_nombre: "Ana Monitoreo",
    origen: "monitoreo",
    cuerpo: "Salió de patio a las 09:00.",
    regla_proponente: null,
    created_at: ENVIADO,
    ...parcial,
  };
}

interface OpcionesFake {
  mensajes?: MensajeFake[];
  escrituraNativa?: boolean;
  alEnviar?: (init: RequestInit) => Promise<unknown>;
  alCargar?: () => Promise<unknown>;
  /** Si devuelve algo para un GET con `antes_de`, eso responde (o lanza). */
  alLeerConAntesDe?: (ruta: string) => Promise<unknown> | undefined;
}

function apiFalsa(opciones: OpcionesFake = {}) {
  const mensajes = [...(opciones.mensajes ?? [])];
  const almacenes = new Map<number, MensajeFake[]>([[102, mensajes]]);
  const listaDe = (id: number) => {
    const lista = almacenes.get(id) ?? [];
    almacenes.set(id, lista);
    return lista;
  };
  const llamadas: Array<{ ruta: string; init: RequestInit | undefined }> = [];
  const handler = async (ruta: string, init?: RequestInit) => {
    llamadas.push({ ruta, init });
    if (ruta.startsWith("/api/v2/fase")) {
      return {
        escritura_nativa: opciones.escrituraNativa ?? true,
        solo_lectura: !(opciones.escrituraNativa ?? true),
        ultimo_refresco: "2026-12-16T12:00:00-06:00",
        atrasado: false,
      };
    }
    const deViaje = /^\/api\/v2\/viajes\/(\d+)\/mensajes(?:\?(.*))?$/.exec(ruta);
    if (deViaje) {
      const viajeId = Number(deViaje[1]);
      const lista = listaDe(viajeId);
      if (init?.method === "POST") {
        if (viajeId === 102 && opciones.alEnviar) return opciones.alEnviar(init);
        const cuerpo = (JSON.parse(String(init.body)) as { cuerpo: string }).cuerpo;
        const nuevo = mensaje({ id: 900 + lista.length, viaje_id: viajeId, cuerpo });
        lista.push(nuevo);
        return nuevo;
      }
      if (viajeId === 102 && opciones.alCargar) return opciones.alCargar();
      if (ruta.includes("antes_de=") && opciones.alLeerConAntesDe) {
        const respuesta = await opciones.alLeerConAntesDe(ruta);
        if (respuesta !== undefined) return respuesta;
      }
      // Contrato nuevo (R2 enmendado): los `limite` más recientes, o los
      // anteriores a `antes_de`, con `hay_anteriores`.
      const params = new URLSearchParams(deViaje[2] ?? "");
      const limite = Number(params.get("limite") ?? 50);
      const antesDe = params.get("antes_de");
      const pool = antesDe === null ? lista : lista.filter((m) => m.id < Number(antesDe));
      return {
        mensajes: pool.slice(-limite),
        total: lista.length,
        hay_anteriores: pool.length > limite,
        limite,
      };
    }
    if (ruta === "/api/v2/notificaciones/mensajes/marcar-leida") {
      return { conversaciones: [], no_leidos: 0, solo_lectura: false };
    }
    throw new Error(`Ruta sin respuesta en la prueba: ${ruta}`);
  };
  // El cliente tipado pide rutas con plantilla (`{id}`) y `params`: se
  // reconstruye la ruta concreta y el init que las pruebas inspeccionan.
  interface OpcionesDeLlamada {
    params?: {
      path?: { id?: number | string };
      query?: Record<string, unknown>;
      header?: Record<string, string>;
    };
    signal?: AbortSignal;
    body?: unknown;
  }
  const concretar = (ruta: string, opts?: OpcionesDeLlamada) => {
    let real = ruta;
    const id = opts?.params?.path?.id;
    if (id !== undefined) real = real.replace("{id}", String(id));
    const query = opts?.params?.query;
    if (query) {
      const params = new URLSearchParams();
      for (const [clave, valor] of Object.entries(query)) {
        if (valor !== undefined) params.set(clave, String(valor));
      }
      const texto = params.toString();
      if (texto) real += `?${texto}`;
    }
    return real;
  };
  const initDe = (opts?: OpcionesDeLlamada, metodo?: string): RequestInit | undefined => {
    if (!opts?.signal && !opts?.params?.header && opts?.body === undefined && !metodo)
      return undefined;
    return {
      ...(metodo ? { method: metodo } : {}),
      ...(opts?.params?.header ? { headers: opts.params.header } : {}),
      ...(opts?.body !== undefined ? { body: JSON.stringify(opts.body) } : {}),
      ...(opts?.signal ? { signal: opts.signal } : {}),
    };
  };
  const api = Object.assign(async (ruta: string, init?: RequestInit) => handler(ruta, init), {
    GET: vi.fn(async (ruta: string, opts?: OpcionesDeLlamada) => ({
      data: await handler(concretar(ruta, opts), initDe(opts)),
    })),
    POST: vi.fn(async (ruta: string, opts?: OpcionesDeLlamada) => ({
      data: await handler(concretar(ruta, opts), initDe(opts, "POST")),
    })),
  }) as unknown as ClienteApi & ReturnType<typeof vi.fn>;
  return { api, llamadas, mensajes };
}

async function campoListo(): Promise<HTMLTextAreaElement> {
  const campo = (await screen.findByLabelText("Mensaje")) as HTMLTextAreaElement;
  // La fase tarda una petición: el campo va deshabilitado hasta saberla.
  await waitFor(() => expect(campo.disabled).toBe(false));
  return campo;
}

function montar(api: ClienteApi, opciones: { viajeId?: number; idSesion?: string | null } = {}) {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });
  let sesion: string | null = opciones.idSesion ?? null;
  const Wrapper = ({ children }: { children: ReactNode }) => (
    <QueryClientProvider client={queryClient}>
      <SesionActiva.Provider value={sesion}>
        <Confirmaciones>{children}</Confirmaciones>
      </SesionActiva.Provider>
    </QueryClientProvider>
  );
  const resultado = render(<ConversacionViaje api={api} viajeId={opciones.viajeId ?? 102} />, {
    wrapper: Wrapper,
  });
  return {
    ...resultado,
    queryClient,
    cambiarViaje: (viajeId: number) =>
      resultado.rerender(<ConversacionViaje api={api} viajeId={viajeId} />),
    cambiarSesion: (idSesion: string | null, viajeId = opciones.viajeId ?? 102) => {
      sesion = idSesion;
      resultado.rerender(<ConversacionViaje api={api} viajeId={viajeId} />);
    },
  };
}

describe("R10: ConversacionViaje", () => {
  it("R10: muestra los tres orígenes con su etiqueta, autor y hora de Ciudad de México", async () => {
    const { api } = apiFalsa({
      mensajes: [
        mensaje({ id: 1, origen: "monitoreo", autor_nombre: "Ana Monitoreo" }),
        mensaje({
          id: 2,
          origen: "cliente",
          autor_nombre: "Eva Editora",
          cuerpo: "Recibido, gracias.",
          created_at: "2026-12-16T19:05:00-06:00",
        }),
        mensaje({
          id: 3,
          origen: "regla",
          autor_nombre: "Motor de reglas",
          regla_proponente: "retraso>30",
          cuerpo: "Va con 35 minutos de retraso.",
          created_at: "2026-12-16T19:40:00-06:00",
        }),
      ],
    });
    montar(api);
    expect(await screen.findByText("Aviso de monitoreo")).toBeTruthy();
    expect(screen.getByText("Monitoreo")).toBeTruthy();
    expect(screen.getByText("Cliente")).toBeTruthy();
    expect(screen.getByText("Ana Monitoreo")).toBeTruthy();
    expect(screen.getByText("Eva Editora")).toBeTruthy();
    expect(screen.getAllByText(/16\/12\/2026/)).toHaveLength(3);
  });

  it("R10: enviar un mensaje válido muestra el Toast y el mensaje aparece en la lista", async () => {
    const { api, mensajes, llamadas } = apiFalsa({
      mensajes: [mensaje()],
      alEnviar: async (init) => {
        const cuerpo = (JSON.parse(String(init?.body)) as { cuerpo: string }).cuerpo;
        const nuevo = mensaje({
          id: 2,
          origen: "cliente",
          autor_nombre: "Eva Editora",
          cuerpo,
        });
        mensajes.push(nuevo);
        return nuevo;
      },
    });
    montar(api);
    const usuario = userEvent.setup();
    await screen.findByText("Salió de patio a las 09:00.");
    await usuario.type(await campoListo(), "¿Llega a tiempo?");
    await usuario.click(screen.getByRole("button", { name: "Enviar mensaje" }));
    expect(await screen.findByText("Mensaje enviado.")).toBeTruthy();
    expect(await screen.findByText("¿Llega a tiempo?")).toBeTruthy();
    const envio = llamadas.find(
      (l) => l.ruta === "/api/v2/viajes/102/mensajes" && l.init?.method === "POST",
    );
    expect(JSON.parse(String(envio?.init?.body))).toEqual({ cuerpo: "¿Llega a tiempo?" });
    expect(screen.getByLabelText("Mensaje")).toHaveProperty("value", "");
  });

  it("R10: un fallo al enviar conserva el texto y muestra el Aviso junto al formulario", async () => {
    const { api } = apiFalsa({
      mensajes: [mensaje()],
      alEnviar: async () => {
        throw new ErrorDeApi(400, "datos_invalidos", "Revisa «cuerpo»: es obligatorio.");
      },
    });
    montar(api);
    const usuario = userEvent.setup();
    await screen.findByText("Salió de patio a las 09:00.");
    const campo = await campoListo();
    await usuario.type(campo, "¿Sigue en ruta?");
    await usuario.click(screen.getByRole("button", { name: "Enviar mensaje" }));
    expect(await screen.findByText("Revisa «cuerpo»: es obligatorio.")).toBeTruthy();
    expect(campo.value).toBe("¿Sigue en ruta?");
  });

  it("R10: tras una pérdida de respuesta, «Reintentar» repite cuerpo y clave con los campos bloqueados", async () => {
    let intentos = 0;
    const claves: unknown[] = [];
    const { api } = apiFalsa({
      mensajes: [mensaje()],
      alEnviar: async (init) => {
        intentos += 1;
        claves.push((init?.headers as Record<string, string> | undefined)?.["Idempotency-Key"]);
        if (intentos === 1) throw new ErrorDeApi(0, "sin_conexion", "Sin conexión.");
        return mensaje({
          id: 2,
          origen: "cliente",
          autor_nombre: "Eva Editora",
          cuerpo: "¿Sigue en ruta?",
        });
      },
    });
    montar(api);
    const usuario = userEvent.setup();
    await screen.findByText("Salió de patio a las 09:00.");
    const campo = await campoListo();
    await usuario.type(campo, "¿Sigue en ruta?");
    await usuario.click(screen.getByRole("button", { name: "Enviar mensaje" }));
    expect(await screen.findByRole("button", { name: "Reintentar" })).toBeTruthy();
    expect(campo.disabled).toBe(true);
    await usuario.click(screen.getByRole("button", { name: "Reintentar" }));
    expect(await screen.findByText("Mensaje enviado.")).toBeTruthy();
    expect(intentos).toBe(2);
    expect(claves[0]).toBeTruthy();
    expect(claves[1]).toBe(claves[0]);
    await waitFor(() => expect(campo.disabled).toBe(false));
    expect(campo.value).toBe("");
  });

  it("R10: con solo_lectura el envío va deshabilitado con su aviso y el historial sigue visible", async () => {
    const { api } = apiFalsa({ mensajes: [mensaje()], escrituraNativa: false });
    montar(api);
    expect(await screen.findByText("Salió de patio a las 09:00.")).toBeTruthy();
    expect(
      await screen.findByText(
        "No se pueden guardar cambios: la aplicación está en modo de solo lectura.",
      ),
    ).toBeTruthy();
    expect(screen.getByRole("button", { name: "Enviar mensaje" })).toHaveProperty("disabled", true);
  });

  it("R10: un cuerpo con HTML se ve como texto literal, sin crear nodos", async () => {
    const { container } = montar(
      apiFalsa({
        mensajes: [mensaje({ cuerpo: '<img src=x onerror="alert(1)"><script>alert(2)</script>' })],
      }).api,
    );
    expect(
      await screen.findByText('<img src=x onerror="alert(1)"><script>alert(2)</script>'),
    ).toBeTruthy();
    expect(container.querySelector("img")).toBeNull();
    expect(container.querySelector("script")).toBeNull();
  });

  it("R10: cliente_lector puede enviar (el formulario no se gatea por rol editor)", async () => {
    const { api, mensajes } = apiFalsa({
      mensajes: [],
      alEnviar: async (init) => {
        const cuerpo = (JSON.parse(String(init?.body)) as { cuerpo: string }).cuerpo;
        const nuevo = mensaje({
          id: 9,
          origen: "cliente",
          autor_nombre: "Lector Bajío",
          cuerpo,
        });
        mensajes.push(nuevo);
        return nuevo;
      },
    });
    montar(api);
    const usuario = userEvent.setup();
    const campo = await campoListo();
    await usuario.type(campo, "Consulta del cliente");
    await usuario.click(screen.getByRole("button", { name: "Enviar mensaje" }));
    expect(await screen.findByText("Consulta del cliente")).toBeTruthy();
  });
});

describe("R13: estados de la conversación", () => {
  it("R13: cargando muestra el esqueleto solo en la lista y el formulario ya está", async () => {
    let resolver!: (valor: unknown) => void;
    const { api } = apiFalsa({
      alCargar: () =>
        new Promise((resolve) => {
          resolver = resolve;
        }),
    });
    montar(api);
    expect(await screen.findByText("Cargando los mensajes")).toBeTruthy();
    // El formulario no espera a la lista (B3): se puede teclear durante la espera.
    const campo = await campoListo();
    const usuario = userEvent.setup();
    await usuario.type(campo, "Borrador durante la carga");
    expect(campo.value).toBe("Borrador durante la carga");
    resolver({ mensajes: [], total: 0, pagina: 1, limite: 100 });
    expect(await screen.findByText("Aún no hay mensajes en este viaje.")).toBeTruthy();
    expect(campo.value).toBe("Borrador durante la carga");
  });

  it("R13: vacío con su mensaje", async () => {
    montar(apiFalsa({ mensajes: [] }).api);
    expect(await screen.findByText("Aún no hay mensajes en este viaje.")).toBeTruthy();
  });

  it("R13: error en la primera carga muestra «Reintentar» y conserva el formulario", async () => {
    const { api } = apiFalsa({
      alCargar: async () => {
        throw new ErrorDeApi(503, "base_no_disponible", "Base no disponible.");
      },
    });
    montar(api);
    const usuario = userEvent.setup();
    const campo = await campoListo();
    await usuario.type(campo, "Texto antes del error");
    expect(
      await screen.findByText("No se pudieron cargar los mensajes. Reintenta en un momento."),
    ).toBeTruthy();
    expect(screen.getByRole("button", { name: "Reintentar" })).toBeTruthy();
    expect(campo).toHaveProperty("value", "Texto antes del error");
  });

  it("R13: una palabra larguísima se parte sin truncar (wrap-break-word y contenedores min-w-0)", async () => {
    const larga = "x".repeat(400);
    const { container } = montar(apiFalsa({ mensajes: [mensaje({ cuerpo: larga })] }).api);
    const cuerpo = await screen.findByText(larga);
    expect(cuerpo.className).toContain("wrap-break-word");
    expect(container.querySelector(".min-w-0")).not.toBeNull();
    expect(cuerpo.textContent).toBe(larga);
  });

  it("R13: el error de campo va asociado al área con aria-describedby y aria-invalid", async () => {
    const { api } = apiFalsa({ mensajes: [] });
    montar(api);
    const usuario = userEvent.setup();
    const campo = await campoListo();
    await usuario.click(screen.getByRole("button", { name: "Enviar mensaje" }));
    const error = await screen.findByText("Escribe un mensaje.");
    expect(campo.getAttribute("aria-invalid")).toBe("true");
    expect(campo.getAttribute("aria-describedby")).toContain(error.id);
    expect(error.id).toBeTruthy();
  });

  it("R10: el formulario muestra el conteo sobre el máximo de 2000", async () => {
    montar(apiFalsa({ mensajes: [] }).api);
    const usuario = userEvent.setup();
    const campo = await campoListo();
    await usuario.type(campo, "Hola mundo");
    expect(screen.getByText("10/2000")).toBeTruthy();
    expect(within(document.body).getByLabelText("Mensaje")).toBe(campo);
  });
});

describe("Cruce web: identidad, clave, contrato nuevo, anuncio y sondeo", () => {
  it("R10/H1: al cambiar de viaje se descartan borrador, error y envío pendiente", async () => {
    const { api, llamadas } = apiFalsa({
      mensajes: [mensaje()],
      alEnviar: async () => {
        throw new ErrorDeApi(500, "interno", "Fallo interno.");
      },
    });
    const { cambiarViaje } = montar(api);
    const usuario = userEvent.setup();
    await screen.findByText("Salió de patio a las 09:00.");
    const campo = await campoListo();
    await usuario.type(campo, "Borrador del 102");
    await usuario.click(screen.getByRole("button", { name: "Enviar mensaje" }));
    expect(await screen.findByRole("button", { name: "Reintentar" })).toBeTruthy();

    cambiarViaje(103);
    const campoNuevo = await campoListo();
    expect(campoNuevo.value).toBe("");
    expect(screen.queryByRole("button", { name: "Reintentar" })).toBeNull();
    expect(
      screen.queryByText("No se pudo enviar el mensaje. Tu conexión parece interrumpida."),
    ).toBeNull();

    // Enviar en el viaje nuevo va a su ruta, sin el cuerpo ni la clave del 102.
    await usuario.type(campoNuevo, "Hola 103");
    await usuario.click(screen.getByRole("button", { name: "Enviar mensaje" }));
    expect(await screen.findByText("Mensaje enviado.")).toBeTruthy();
    const posts103 = llamadas.filter(
      (l) => l.ruta === "/api/v2/viajes/103/mensajes" && l.init?.method === "POST",
    );
    expect(posts103).toHaveLength(1);
    expect(JSON.parse(String(posts103[0]?.init?.body))).toEqual({ cuerpo: "Hola 103" });
  });

  it("R10/H1: una respuesta tardía del viaje anterior no toca el nuevo", async () => {
    let resolver!: (valor: unknown) => void;
    const { api } = apiFalsa({
      mensajes: [mensaje()],
      alEnviar: () =>
        new Promise((resolve) => {
          resolver = resolve;
        }),
    });
    const { cambiarViaje } = montar(api);
    const usuario = userEvent.setup();
    await screen.findByText("Salió de patio a las 09:00.");
    const campo = await campoListo();
    await usuario.type(campo, "Tarde");
    await usuario.click(screen.getByRole("button", { name: "Enviar mensaje" }));

    cambiarViaje(103);
    const campoNuevo = await campoListo();
    expect(campoNuevo.value).toBe("");
    await act(async () => {
      resolver(mensaje({ id: 55, cuerpo: "Tarde" }));
    });
    await waitFor(() => expect(campoNuevo.value).toBe(""));
    expect(screen.queryByText("Mensaje enviado.")).toBeNull();
    expect(screen.queryByText("Tarde")).toBeNull();
  });

  it("R10/H1/H6: al cambiar de sesión se descartan el borrador y se vuelve a pedir la conversación", async () => {
    const { api, llamadas } = apiFalsa({ mensajes: [mensaje()] });
    const { cambiarSesion } = montar(api, { idSesion: "ses-1" });
    const usuario = userEvent.setup();
    await screen.findByText("Salió de patio a las 09:00.");
    const campo = await campoListo();
    await usuario.type(campo, "Borrador de la sesión 1");
    const getsAntes = llamadas.filter(
      (l) => l.ruta.startsWith("/api/v2/viajes/102/mensajes") && l.init?.method !== "POST",
    ).length;

    cambiarSesion("ses-2");
    const campoNuevo = await campoListo();
    expect(campoNuevo.value).toBe("");
    await waitFor(() =>
      expect(
        llamadas.filter(
          (l) => l.ruta.startsWith("/api/v2/viajes/102/mensajes") && l.init?.method !== "POST",
        ).length,
      ).toBeGreaterThan(getsAntes),
    );
  });

  it("R10/H2: si el cuerpo cambia tras un 400, la clave de idempotencia es otra", async () => {
    const claves: unknown[] = [];
    let intentos = 0;
    const { api, mensajes } = apiFalsa({
      mensajes: [mensaje()],
      alEnviar: async (init) => {
        intentos += 1;
        claves.push((init.headers as Record<string, string> | undefined)?.["Idempotency-Key"]);
        if (intentos === 1)
          throw new ErrorDeApi(400, "datos_invalidos", "Revisa «cuerpo»: es obligatorio.");
        const cuerpo = (JSON.parse(String(init.body)) as { cuerpo: string }).cuerpo;
        const nuevo = mensaje({ id: 2, cuerpo });
        mensajes.push(nuevo);
        return nuevo;
      },
    });
    montar(api);
    const usuario = userEvent.setup();
    await screen.findByText("Salió de patio a las 09:00.");
    const campo = await campoListo();
    await usuario.type(campo, "Primer texto");
    await usuario.click(screen.getByRole("button", { name: "Enviar mensaje" }));
    expect(await screen.findByText("Revisa «cuerpo»: es obligatorio.")).toBeTruthy();

    fireEvent.change(campo, { target: { value: "Segundo texto" } });
    await usuario.click(screen.getByRole("button", { name: "Enviar mensaje" }));
    expect(await screen.findByText("Mensaje enviado.")).toBeTruthy();
    expect(claves).toHaveLength(2);
    expect(claves[0]).toBeTruthy();
    expect(claves[1]).toBeTruthy();
    expect(claves[1]).not.toBe(claves[0]);
  });

  it("R10/R2: abre en los más recientes y «Ver mensajes anteriores» agrega arriba sin duplicar ni perderlos con el sondeo", async () => {
    const muchos = Array.from({ length: 120 }, (_, i) =>
      mensaje({ id: i + 1, cuerpo: `Mensaje ${i + 1}` }),
    );
    const { api, llamadas, mensajes } = apiFalsa({ mensajes: muchos });
    const { queryClient } = montar(api);
    const usuario = userEvent.setup();
    expect(await screen.findByText("Mensaje 120")).toBeTruthy();
    expect(screen.queryByText("Mensaje 1")).toBeNull();
    expect(llamadas.filter((l) => l.ruta.includes("antes_de"))).toHaveLength(0);

    await usuario.click(screen.getByRole("button", { name: "Ver mensajes anteriores" }));
    expect(await screen.findByText("Mensaje 70")).toBeTruthy();
    expect(screen.queryByText("Mensaje 20")).toBeNull();

    await usuario.click(screen.getByRole("button", { name: "Ver mensajes anteriores" }));
    expect(await screen.findByText("Mensaje 1")).toBeTruthy();
    expect(screen.getAllByText("Mensaje 120")).toHaveLength(1);
    expect(screen.queryByRole("button", { name: "Ver mensajes anteriores" })).toBeNull();

    // El sondeo trae uno nuevo: los anteriores cargados siguen ahí, sin duplicar.
    // (El temporizador del sondeo lo prueba M1; aquí se refresca la consulta.)
    mensajes.push(mensaje({ id: 121, cuerpo: "Mensaje 121" }));
    await act(async () => {
      await queryClient.refetchQueries({ queryKey: ["viaje-mensajes"] });
    });
    expect(await screen.findByText("Mensaje 121")).toBeTruthy();
    expect(screen.getByText("Mensaje 1")).toBeTruthy();
    expect(screen.getAllByText("Mensaje 121")).toHaveLength(1);
    // Los 121 en orden y sin repetir (el 71 no debe perderse entre lotes).
    const cuerpos = screen
      .getAllByRole("listitem")
      .map((li) => li.querySelectorAll("p")[1]?.textContent);
    expect(cuerpos).toEqual(Array.from({ length: 121 }, (_, i) => `Mensaje ${i + 1}`));
  });

  it("R10/R2: si entre sondeos llegan más de 50, el hueco se rellena con antes_de hasta enlazar", async () => {
    const muchos = Array.from({ length: 120 }, (_, i) =>
      mensaje({ id: i + 1, cuerpo: `Mensaje ${i + 1}` }),
    );
    const { api, mensajes } = apiFalsa({ mensajes: muchos });
    const { queryClient } = montar(api);
    expect(await screen.findByText("Mensaje 120")).toBeTruthy();
    expect(screen.queryByText("Mensaje 70")).toBeNull();

    // Llegan 55 de golpe: la página reciente pasa a 126–175 y falta enlazar.
    for (let id = 121; id <= 175; id++) mensajes.push(mensaje({ id, cuerpo: `Mensaje ${id}` }));
    await act(async () => {
      await queryClient.refetchQueries({ queryKey: ["viaje-mensajes"] });
    });
    expect(await screen.findByText("Mensaje 121")).toBeTruthy();
    expect(await screen.findByText("Mensaje 175")).toBeTruthy();
    const cuerpos = screen
      .getAllByRole("listitem")
      .map((li) => li.querySelectorAll("p")[1]?.textContent);
    expect(cuerpos).toEqual(Array.from({ length: 105 }, (_, i) => `Mensaje ${i + 71}`));
    // Los anteriores a lo ya conocido siguen sin cargar (hay botón para ellos).
    expect(screen.queryByRole("button", { name: "Ver mensajes anteriores" })).toBeTruthy();
  });

  it("R10/H2: el reintento que recibe solo_lectura conserva la clave del envío incierto", async () => {
    const claves: unknown[] = [];
    let intentos = 0;
    const { api, mensajes } = apiFalsa({
      mensajes: [mensaje()],
      alEnviar: async (init) => {
        intentos += 1;
        claves.push((init.headers as Record<string, string> | undefined)?.["Idempotency-Key"]);
        if (intentos === 1) throw new ErrorDeApi(0, "sin_conexion", "Sin conexión.");
        if (intentos === 2)
          throw new ErrorDeApi(503, "solo_lectura", "La aplicación está en modo de solo lectura.");
        const cuerpo = (JSON.parse(String(init.body)) as { cuerpo: string }).cuerpo;
        const nuevo = mensaje({ id: 2, cuerpo });
        mensajes.push(nuevo);
        return nuevo;
      },
    });
    montar(api);
    const usuario = userEvent.setup();
    await screen.findByText("Salió de patio a las 09:00.");
    const campo = await campoListo();
    await usuario.type(campo, "¿Sigue en ruta?");
    await usuario.click(screen.getByRole("button", { name: "Enviar mensaje" }));
    expect(await screen.findByRole("button", { name: "Reintentar" })).toBeTruthy();

    // El reintento recibe solo_lectura: el primer envío pudo haberse guardado.
    await usuario.click(screen.getByRole("button", { name: "Reintentar" }));
    expect(await screen.findByText("La aplicación está en modo de solo lectura.")).toBeTruthy();

    // Seguir editando y reenviar el mismo texto reusa la misma clave: no duplica.
    await usuario.click(screen.getByRole("button", { name: "Seguir editando" }));
    await usuario.click(screen.getByRole("button", { name: "Enviar mensaje" }));
    expect(await screen.findByText("Mensaje enviado.")).toBeTruthy();
    expect(claves).toHaveLength(3);
    expect(claves[1]).toBe(claves[0]);
    expect(claves[2]).toBe(claves[0]);
  });

  it("R10: la lista se desplaza en su contenedor y avisa con botón si llega algo estando arriba", async () => {
    const { api, mensajes } = apiFalsa({ mensajes: [mensaje()] });
    const { queryClient } = montar(api);
    const usuario = userEvent.setup();
    await screen.findByText("Salió de patio a las 09:00.");

    const contenedor = screen.getByRole("region", { name: "Lista de mensajes" });
    expect(contenedor.getAttribute("tabindex")).toBe("0");
    expect(contenedor.className).toContain("overflow-y-auto");
    expect(contenedor.className).toContain("max-h-96");

    // Estando al final (apertura), lo nuevo no muestra el botón.
    mensajes.push(mensaje({ id: 2, cuerpo: "Segundo mensaje" }));
    await act(async () => {
      await queryClient.refetchQueries({ queryKey: ["viaje-mensajes"] });
    });
    expect(await screen.findByText("Segundo mensaje")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "1 mensaje nuevo" })).toBeNull();

    // La persona sube a leer arriba: el siguiente mensaje ofrece el botón.
    Object.defineProperties(contenedor, {
      scrollHeight: { value: 1000, configurable: true },
      clientHeight: { value: 200, configurable: true },
    });
    contenedor.scrollTop = 0;
    fireEvent.scroll(contenedor);
    mensajes.push(mensaje({ id: 3, cuerpo: "Tercer mensaje" }));
    await act(async () => {
      await queryClient.refetchQueries({ queryKey: ["viaje-mensajes"] });
    });
    expect(await screen.findByText("Tercer mensaje")).toBeTruthy();
    const botonNuevo = await screen.findByRole("button", { name: "1 mensaje nuevo" });
    await usuario.click(botonNuevo);
    expect(screen.queryByRole("button", { name: "1 mensaje nuevo" })).toBeNull();
    expect(contenedor.scrollTop).toBe(1000);
  });

  it("R13/H5: salir de un campo intacto no marca error y el sondeo anuncia solo el resumen", async () => {
    const { api, mensajes } = apiFalsa({ mensajes: [mensaje()] });
    const { queryClient } = montar(api);
    const usuario = userEvent.setup();
    await screen.findByText("Salió de patio a las 09:00.");
    const campo = await campoListo();
    await usuario.click(campo);
    await usuario.tab();
    expect(campo.getAttribute("aria-invalid")).toBeNull();
    expect(screen.queryByText("Escribe un mensaje.")).toBeNull();

    expect(screen.queryByText("1 mensaje nuevo")).toBeNull();
    mensajes.push(
      mensaje({ id: 2, cuerpo: "Segundo mensaje", autor_nombre: "Eva Editora", origen: "cliente" }),
    );
    await act(async () => {
      await queryClient.refetchQueries({ queryKey: ["viaje-mensajes"] });
    });
    expect(await screen.findByText("1 mensaje nuevo")).toBeTruthy();
    expect(await screen.findByText("Segundo mensaje")).toBeTruthy();
    // La lista queda fuera de toda región viva; anuncia un único <output>.
    expect(screen.getByRole("list").getAttribute("aria-live")).toBeNull();
    expect(document.querySelectorAll("output")).toHaveLength(1);
    expect(document.querySelector("output")?.getAttribute("aria-live")).toBe("polite");
  });

  it("R10/M1: el sondeo vuelve a pedir la conversación a los 30 s", async () => {
    vi.useFakeTimers();
    const { api, llamadas } = apiFalsa({ mensajes: [mensaje()] });
    montar(api);
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    expect(screen.getByText("Salió de patio a las 09:00.")).toBeTruthy();
    const gets = () =>
      llamadas.filter(
        (l) => l.ruta.startsWith("/api/v2/viajes/102/mensajes") && l.init?.method !== "POST",
      ).length;
    expect(gets()).toBe(1);
    await act(async () => {
      await vi.advanceTimersByTimeAsync(30_000);
    });
    expect(gets()).toBeGreaterThan(1);
  });

  it("R10/M3: un cuerpo de más de 2000 caracteres no se envía y el error queda asociado", async () => {
    const { api, llamadas } = apiFalsa({ mensajes: [] });
    montar(api);
    const usuario = userEvent.setup();
    await screen.findByText("Aún no hay mensajes en este viaje.");
    const campo = await campoListo();
    fireEvent.change(campo, { target: { value: "x".repeat(2001) } });
    expect(screen.getByText("2001/2000")).toBeTruthy();
    await usuario.click(screen.getByRole("button", { name: "Enviar mensaje" }));
    const error = await screen.findByText("El mensaje puede tener hasta 2000 caracteres.");
    expect(campo.getAttribute("aria-invalid")).toBe("true");
    expect(campo.getAttribute("aria-describedby")).toContain(error.id);
    expect(llamadas.filter((l) => l.init?.method === "POST")).toHaveLength(0);
  });

  it("R10/R2: si el relleno del hueco falla, el siguiente sondeo lo reintenta hasta enlazar", async () => {
    let fallarRelleno = true;
    const muchos = Array.from({ length: 120 }, (_, i) =>
      mensaje({ id: i + 1, cuerpo: `Mensaje ${i + 1}` }),
    );
    const { api, mensajes } = apiFalsa({
      mensajes: muchos,
      alLeerConAntesDe: async () => {
        if (fallarRelleno) throw new ErrorDeApi(0, "sin_conexion", "Sin conexión.");
        return undefined;
      },
    });
    const { queryClient } = montar(api);
    expect(await screen.findByText("Mensaje 120")).toBeTruthy();

    // Llegan 55 de golpe y el primer relleno del hueco se corta por la red.
    for (let id = 121; id <= 175; id++) mensajes.push(mensaje({ id, cuerpo: `Mensaje ${id}` }));
    await act(async () => {
      await queryClient.refetchQueries({ queryKey: ["viaje-mensajes"] });
    });
    expect(await screen.findByText("Mensaje 175")).toBeTruthy();
    // El hueco queda visible: faltan 121–125.
    expect(screen.queryByText("Mensaje 123")).toBeNull();

    // Segundo sondeo, sin mensajes nuevos: el hueco se reintenta y enlaza.
    fallarRelleno = false;
    await act(async () => {
      await queryClient.refetchQueries({ queryKey: ["viaje-mensajes"] });
    });
    expect(await screen.findByText("Mensaje 123")).toBeTruthy();
    const cuerpos = screen
      .getAllByRole("listitem")
      .map((li) => li.querySelectorAll("p")[1]?.textContent);
    expect(cuerpos).toEqual(Array.from({ length: 105 }, (_, i) => `Mensaje ${i + 71}`));
  });

  it("R13/H5: cada llegada se anuncia aunque el resumen se repita", async () => {
    const { api, mensajes } = apiFalsa({ mensajes: [mensaje()] });
    const { queryClient } = montar(api);
    await screen.findByText("Salió de patio a las 09:00.");

    const salida = document.querySelector("output");
    expect(salida).not.toBeNull();
    const textos: string[] = [];
    const observador = new MutationObserver(() => {
      textos.push(salida?.textContent ?? "");
    });
    observador.observe(salida!, { childList: true, characterData: true, subtree: true });

    mensajes.push(mensaje({ id: 2, cuerpo: "Segundo mensaje" }));
    await act(async () => {
      await queryClient.refetchQueries({ queryKey: ["viaje-mensajes"] });
    });
    expect(await screen.findByText("Segundo mensaje")).toBeTruthy();
    await waitFor(() => expect(textos).toContain("1 mensaje nuevo"));

    mensajes.push(mensaje({ id: 3, cuerpo: "Tercer mensaje" }));
    await act(async () => {
      await queryClient.refetchQueries({ queryKey: ["viaje-mensajes"] });
    });
    expect(await screen.findByText("Tercer mensaje")).toBeTruthy();
    // El mismo resumen llega dos veces, con el vaciado intermedio que hace
    // que el lector de pantalla lo vuelva a anunciar.
    await waitFor(() => expect(textos.filter((t) => t === "1 mensaje nuevo")).toHaveLength(2));
    const primera = textos.indexOf("1 mensaje nuevo");
    const segunda = textos.lastIndexOf("1 mensaje nuevo");
    expect(textos.slice(primera + 1, segunda)).toContain("");
    observador.disconnect();
  });

  it("R12/R8: al mostrarse la conversación marca leída hasta el último mensaje mostrado", async () => {
    const { api, llamadas } = apiFalsa({
      mensajes: [mensaje({ id: 4 }), mensaje({ id: 7, cuerpo: "Último visto." })],
    });
    const { queryClient } = montar(api, { idSesion: "ses-1" });
    expect(await screen.findByText("Último visto.")).toBeTruthy();
    await waitFor(() =>
      expect(llamadas.some((l) => l.ruta === "/api/v2/notificaciones/mensajes/marcar-leida")).toBe(
        true,
      ),
    );
    const marca = llamadas.find((l) => l.ruta === "/api/v2/notificaciones/mensajes/marcar-leida")!;
    expect(JSON.parse(String(marca.init?.body))).toEqual({ viaje_id: 102, hasta: 7 });
    // La respuesta reemplaza la caché de la campana (clave con la sesión),
    // así el aviso desaparece sin esperar al sondeo de 30 s.
    await waitFor(() =>
      expect(queryClient.getQueryData(["notificaciones", "mensajes", "ses-1"])).toEqual({
        conversaciones: [],
        no_leidos: 0,
        solo_lectura: false,
      }),
    );
  });

  it("R12: si la conversación no se puede mostrar no se marca", async () => {
    const { api, llamadas } = apiFalsa({
      mensajes: [mensaje({ id: 4 })],
      alCargar: async () => {
        throw new Error("500 al cargar");
      },
    });
    montar(api, { idSesion: "ses-1" });
    expect(await screen.findByText(/No se pudieron cargar los mensajes/)).toBeTruthy();
    await new Promise((resolve) => setTimeout(resolve, 30));
    expect(llamadas.some((l) => l.ruta === "/api/v2/notificaciones/mensajes/marcar-leida")).toBe(
      false,
    );
  });

  it("R12: en solo lectura no se marca aunque la conversación se muestre", async () => {
    const { api, llamadas } = apiFalsa({
      mensajes: [mensaje({ id: 4 })],
      escrituraNativa: false,
    });
    montar(api, { idSesion: "ses-1" });
    expect(await screen.findByText("Salió de patio a las 09:00.")).toBeTruthy();
    await new Promise((resolve) => setTimeout(resolve, 30));
    expect(llamadas.some((l) => l.ruta === "/api/v2/notificaciones/mensajes/marcar-leida")).toBe(
      false,
    );
  });
});
