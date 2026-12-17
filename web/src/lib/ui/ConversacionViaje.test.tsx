// @vitest-environment happy-dom
// Conversación del viaje (migracion-mensajes-viaje, R10 y estados de R13).
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ReactNode } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { ClienteApi } from "../auth/api";
import { ErrorDeApi } from "../api/cliente";
import { ConversacionViaje } from "./ConversacionViaje";
import { Confirmaciones } from "./Toast";

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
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
}

function apiFalsa(opciones: OpcionesFake = {}) {
  const mensajes = [...(opciones.mensajes ?? [])];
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
    if (ruta === "/api/v2/viajes/102/mensajes" && init?.method === "POST") {
      return opciones.alEnviar
        ? opciones.alEnviar(init)
        : { mensajes: [...mensajes], total: mensajes.length, pagina: 1, limite: 100 };
    }
    if (ruta.startsWith("/api/v2/viajes/102/mensajes")) {
      if (opciones.alCargar) return opciones.alCargar();
      return { mensajes, total: mensajes.length, pagina: 1, limite: 100 };
    }
    throw new Error(`Ruta sin respuesta en la prueba: ${ruta}`);
  };
  const api = Object.assign(async (ruta: string, init?: RequestInit) => handler(ruta, init), {
    GET: vi.fn(async (ruta: string, opts?: { signal?: AbortSignal }) => ({
      data: await handler(ruta, opts?.signal ? { signal: opts.signal } : undefined),
    })),
    POST: vi.fn(async (ruta: string, opts?: { body?: unknown }) => ({
      data: await handler(ruta, {
        method: "POST",
        ...(opts?.body !== undefined ? { body: JSON.stringify(opts.body) } : {}),
      }),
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

function montar(api: ClienteApi) {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });
  const Wrapper = ({ children }: { children: ReactNode }) => (
    <QueryClientProvider client={queryClient}>
      <Confirmaciones>{children}</Confirmaciones>
    </QueryClientProvider>
  );
  return render(<ConversacionViaje api={api} viajeId={102} />, { wrapper: Wrapper });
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
