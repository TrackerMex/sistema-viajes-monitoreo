// @vitest-environment happy-dom
// Aviso al operador por WhatsApp (migracion-mensajes-viaje, R11).
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ReactNode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { ClienteApi } from "../auth/api";
import { SesionActiva } from "../auth/estado";
import { ErrorDeApi } from "../api/cliente";
import { DialogoAvisoOperador } from "./DialogoAvisoOperador";
import { Confirmaciones } from "./Toast";

// happy-dom navega de verdad: sin esto, cada corrida pediría la URL a WhatsApp.
beforeEach(() => {
  vi.stubGlobal("open", vi.fn());
});

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

interface OpcionesFake {
  escrituraNativa?: boolean;
  alAvisar?: (init: RequestInit) => Promise<unknown>;
}

function apiFalsa(opciones: OpcionesFake = {}) {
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
    if (/^\/api\/v2\/viajes\/\d+\/avisos-operador$/.test(ruta)) {
      return opciones.alAvisar
        ? opciones.alAvisar(init ?? {})
        : { aviso: { id: 1 }, wa_me_url: "https://wa.me/521234567890?text=Hola" };
    }
    throw new Error(`Ruta sin respuesta en la prueba: ${ruta}`);
  };
  interface OpcionesDeLlamada {
    params?: { path?: { id?: number | string }; header?: Record<string, string> };
    signal?: AbortSignal;
    body?: unknown;
  }
  const concretar = (ruta: string, opts?: OpcionesDeLlamada) => {
    const id = opts?.params?.path?.id;
    return id === undefined ? ruta : ruta.replace("{id}", String(id));
  };
  const api = Object.assign(async (ruta: string, init?: RequestInit) => handler(ruta, init), {
    GET: vi.fn(async (ruta: string, opts?: OpcionesDeLlamada) => ({
      data: await handler(
        concretar(ruta, opts),
        opts?.signal ? { signal: opts.signal } : undefined,
      ),
    })),
    POST: vi.fn(async (ruta: string, opts?: OpcionesDeLlamada) => ({
      data: await handler(concretar(ruta, opts), {
        method: "POST",
        ...(opts?.params?.header ? { headers: opts.params.header } : {}),
        ...(opts?.signal ? { signal: opts.signal } : {}),
        ...(opts?.body !== undefined ? { body: JSON.stringify(opts.body) } : {}),
      }),
    })),
  }) as unknown as ClienteApi & ReturnType<typeof vi.fn>;
  return { api, llamadas };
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
  const viajeInicial = opciones.viajeId ?? 102;
  const resultado = render(<DialogoAvisoOperador api={api} viajeId={viajeInicial} />, {
    wrapper: Wrapper,
  });
  return {
    ...resultado,
    cambiarViaje: (viajeId: number) =>
      resultado.rerender(<DialogoAvisoOperador api={api} viajeId={viajeId} />),
    cambiarSesion: (idSesion: string | null) => {
      sesion = idSesion;
      resultado.rerender(<DialogoAvisoOperador api={api} viajeId={viajeInicial} />);
    },
  };
}

/** Primer envío colgado hasta que se aborte; el segundo confirma con 201. */
function escenarioCancelacion() {
  let intentos = 0;
  const claves: unknown[] = [];
  let senal: AbortSignal | undefined;
  const alAvisar = async (init: RequestInit) => {
    intentos += 1;
    claves.push((init.headers as Record<string, string> | undefined)?.["Idempotency-Key"]);
    if (intentos === 1) {
      senal = init.signal ?? undefined;
      return await new Promise<never>((_resolve, rechazar) => {
        init.signal?.addEventListener("abort", () =>
          rechazar(new DOMException("Aborted", "AbortError")),
        );
      });
    }
    return { aviso: { id: 9 }, wa_me_url: "https://wa.me/521234567890?text=Hola" };
  };
  return {
    alAvisar,
    claves,
    get intentos() {
      return intentos;
    },
    get senal() {
      return senal;
    },
  };
}

async function abrirDialogo() {
  const usuario = userEvent.setup();
  await usuario.click(screen.getByRole("button", { name: "Avisar al operador por WhatsApp" }));
  return usuario;
}

async function campoListo(): Promise<HTMLTextAreaElement> {
  // El diálogo se carga diferido (chunk perezoso): se espera a que el campo
  // exista en vez de buscarlo al instante.
  const campo = (await screen.findByLabelText("Mensaje para el operador")) as HTMLTextAreaElement;
  await waitFor(() => expect(campo.disabled).toBe(false));
  return campo;
}

describe("R11: DialogoAvisoOperador", () => {
  it("R11: al confirmar con 201 abre wa.me en pestaña nueva con noopener,noreferrer y muestra el Toast, sin enseñar el teléfono", async () => {
    const abrir = vi.fn();
    vi.stubGlobal("open", abrir);
    const { api, llamadas } = apiFalsa();
    montar(api);
    const usuario = await abrirDialogo();
    await usuario.type(await campoListo(), "¿Cómo va la ruta?");
    await usuario.click(screen.getByRole("button", { name: "Enviar aviso" }));

    await waitFor(() => expect(abrir).toHaveBeenCalledTimes(1));
    expect(abrir).toHaveBeenCalledWith(
      "https://wa.me/521234567890?text=Hola",
      "_blank",
      "noopener,noreferrer",
    );
    // La frase sale dos veces: en el Toast y en el título del Aviso del diálogo.
    await waitFor(() =>
      expect(screen.getAllByText("Aviso registrado en la bitácora")).toHaveLength(2),
    );
    const envio = llamadas.find((l) => l.ruta.endsWith("/avisos-operador"));
    expect(JSON.parse(String(envio?.init?.body))).toEqual({ mensaje: "¿Cómo va la ruta?" });
    expect(
      (envio?.init?.headers as Record<string, string> | undefined)?.["Idempotency-Key"],
    ).toBeTruthy();
    expect(document.body.textContent).not.toContain("521234567890");

    // Respaldo: el diálogo no se cierra tras el 201. Muestra el registro y el
    // enlace a la misma URL, por si el navegador bloqueó la pestaña.
    const dialogo = screen.getByRole("dialog");
    expect(within(dialogo).getByText("Aviso registrado en la bitácora")).toBeTruthy();
    const enlace = within(dialogo).getByRole("link", { name: "Abrir WhatsApp" });
    expect(enlace.getAttribute("href")).toBe("https://wa.me/521234567890?text=Hola");
    expect(enlace.getAttribute("target")).toBe("_blank");
    expect(enlace.getAttribute("rel")).toBe("noopener noreferrer");
    // El teléfono sigue sin verse en ningún texto (solo va en el href).
    expect(dialogo.textContent).not.toContain("521234567890");
    // Usar el respaldo no vuelve a registrar el aviso.
    enlace.addEventListener("click", (evento) => evento.preventDefault());
    await usuario.click(enlace);
    expect(llamadas.filter((l) => l.ruta.endsWith("/avisos-operador"))).toHaveLength(1);
  });

  it("R11: con 400 no se abre ninguna pestaña y el texto se conserva en el diálogo", async () => {
    const abrir = vi.fn();
    vi.stubGlobal("open", abrir);
    const { api } = apiFalsa({
      alAvisar: async () => {
        throw new ErrorDeApi(
          400,
          "datos_invalidos",
          "Revisa «mensaje»: este viaje no tiene un teléfono válido para el operador.",
        );
      },
    });
    montar(api);
    const usuario = await abrirDialogo();
    const campo = await campoListo();
    await usuario.type(campo, "¿Cómo va la ruta?");
    await usuario.click(screen.getByRole("button", { name: "Enviar aviso" }));
    expect(await screen.findByText(/no tiene un teléfono válido/)).toBeTruthy();
    expect(abrir).not.toHaveBeenCalled();
    expect(campo.value).toBe("¿Cómo va la ruta?");
    // Sin 201 no hay respaldo que abrir.
    expect(screen.queryByRole("link", { name: "Abrir WhatsApp" })).toBeNull();
    // El diálogo sigue abierto con lo escrito.
    expect(screen.getByRole("button", { name: "Enviar aviso" })).toBeTruthy();
  });

  it("R11: con 503 solo_lectura no se abre pestaña y el texto se conserva", async () => {
    const abrir = vi.fn();
    vi.stubGlobal("open", abrir);
    const { api } = apiFalsa({
      alAvisar: async () => {
        throw new ErrorDeApi(503, "solo_lectura", "La aplicación está en modo de solo lectura.");
      },
    });
    montar(api);
    const usuario = await abrirDialogo();
    const campo = await campoListo();
    await usuario.type(campo, "¿Cómo va la ruta?");
    await usuario.click(screen.getByRole("button", { name: "Enviar aviso" }));
    expect(await screen.findByText("La aplicación está en modo de solo lectura.")).toBeTruthy();
    expect(abrir).not.toHaveBeenCalled();
    expect(campo.value).toBe("¿Cómo va la ruta?");
  });

  it("R11: sin escritura nativa el envío va deshabilitado con su aviso", async () => {
    const { api } = apiFalsa({ escrituraNativa: false });
    montar(api);
    await abrirDialogo();
    expect(
      await screen.findByText("No se pueden guardar cambios: la aplicación está en solo lectura."),
    ).toBeTruthy();
    expect(screen.getByRole("button", { name: "Enviar aviso" })).toHaveProperty("disabled", true);
  });

  it("R11: la validación de 1 a 1000 caracteres va asociada al área y no llama a la API", async () => {
    const abrir = vi.fn();
    vi.stubGlobal("open", abrir);
    const { api, llamadas } = apiFalsa();
    montar(api);
    const usuario = await abrirDialogo();
    await usuario.click(screen.getByRole("button", { name: "Enviar aviso" }));
    const error = await screen.findByText("Escribe el aviso para el operador.");
    const campo = await campoListo();
    expect(campo.getAttribute("aria-invalid")).toBe("true");
    expect(campo.getAttribute("aria-describedby")).toContain(error.id);
    expect(error.id).toBeTruthy();
    expect(llamadas.filter((l) => l.ruta.endsWith("/avisos-operador"))).toHaveLength(0);
    expect(abrir).not.toHaveBeenCalled();
  });

  it("R11: más de 1000 caracteres no se envía y el error queda asociado", async () => {
    const abrir = vi.fn();
    vi.stubGlobal("open", abrir);
    const { api, llamadas } = apiFalsa();
    montar(api);
    await abrirDialogo();
    const campo = await campoListo();
    fireEvent.change(campo, { target: { value: "x".repeat(1001) } });
    expect(screen.getByText("1001/1000")).toBeTruthy();
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Enviar aviso" }));
    const error = await screen.findByText("El aviso puede tener hasta 1000 caracteres.");
    expect(campo.getAttribute("aria-invalid")).toBe("true");
    expect(campo.getAttribute("aria-describedby")).toContain(error.id);
    expect(llamadas.filter((l) => l.ruta.endsWith("/avisos-operador"))).toHaveLength(0);
    expect(abrir).not.toHaveBeenCalled();
  });
});

describe("Cruce web: identidad, clave y cancelación incierta", () => {
  it("R11/H1: al cambiar de viaje se descartan borrador, error y envío pendiente", async () => {
    const { api } = apiFalsa({
      alAvisar: async () => {
        throw new ErrorDeApi(500, "interno", "Fallo interno.");
      },
    });
    const { cambiarViaje } = montar(api);
    const usuario = await abrirDialogo();
    await usuario.type(await campoListo(), "Borrador del 102");
    await usuario.click(screen.getByRole("button", { name: "Enviar aviso" }));
    expect(await screen.findByRole("button", { name: "Reintentar" })).toBeTruthy();

    cambiarViaje(103);
    expect(screen.queryByRole("dialog")).toBeNull();
    await abrirDialogo();
    const campo = await campoListo();
    expect(campo.value).toBe("");
    expect(screen.queryByRole("button", { name: "Reintentar" })).toBeNull();
    expect(
      screen.queryByText("No se pudo registrar el aviso. Tu conexión parece interrumpida."),
    ).toBeNull();
  });

  it("R11/H1: al cambiar de sesión el diálogo vuelve a empezar", async () => {
    const { api } = apiFalsa();
    const { cambiarSesion } = montar(api, { idSesion: "ses-1" });
    const usuario = await abrirDialogo();
    await usuario.type(await campoListo(), "Borrador de la sesión 1");

    cambiarSesion("ses-2");
    expect(screen.queryByRole("dialog")).toBeNull();
    await abrirDialogo();
    expect((await campoListo()).value).toBe("");
  });

  it("R11/H2: si el cuerpo cambia tras un 400, la clave de idempotencia es otra", async () => {
    const claves: unknown[] = [];
    let intentos = 0;
    const { api } = apiFalsa({
      alAvisar: async (init) => {
        intentos += 1;
        claves.push((init.headers as Record<string, string> | undefined)?.["Idempotency-Key"]);
        if (intentos === 1)
          throw new ErrorDeApi(
            400,
            "datos_invalidos",
            "Revisa «mensaje»: este viaje no tiene un teléfono válido para el operador.",
          );
        return { aviso: { id: 3 }, wa_me_url: "https://wa.me/521234567890?text=Hola" };
      },
    });
    montar(api);
    const usuario = await abrirDialogo();
    const campo = await campoListo();
    await usuario.type(campo, "Aviso uno");
    await usuario.click(screen.getByRole("button", { name: "Enviar aviso" }));
    expect(await screen.findByText(/no tiene un teléfono válido/)).toBeTruthy();

    fireEvent.change(campo, { target: { value: "Aviso dos" } });
    await usuario.click(screen.getByRole("button", { name: "Enviar aviso" }));
    expect(await screen.findByRole("link", { name: "Abrir WhatsApp" })).toBeTruthy();
    expect(claves).toHaveLength(2);
    expect(claves[0]).toBeTruthy();
    expect(claves[1]).toBeTruthy();
    expect(claves[1]).not.toBe(claves[0]);
  });

  it("R11/H2/M4: cancelar a medio envío aborta la petición; al reabrir se avisa de la incertidumbre y «Reintentar» repite cuerpo y clave", async () => {
    vi.stubGlobal("open", vi.fn());
    const escenario = escenarioCancelacion();
    const { api } = apiFalsa({ alAvisar: escenario.alAvisar });
    montar(api);
    const usuario = await abrirDialogo();
    const campo = await campoListo();
    await usuario.type(campo, "Aviso uno");
    await usuario.click(screen.getByRole("button", { name: "Enviar aviso" }));
    await waitFor(() => expect(escenario.intentos).toBe(1));

    await usuario.click(screen.getByRole("button", { name: "Cancelar" }));
    // M4: la petición en curso se aborta de verdad al cancelar.
    await waitFor(() => expect(escenario.senal?.aborted).toBe(true));
    expect(screen.queryByRole("dialog")).toBeNull();

    await usuario.click(screen.getByRole("button", { name: "Avisar al operador por WhatsApp" }));
    expect(await screen.findByText(/pudo haberse registrado/)).toBeTruthy();
    // Con el envío incierto pendiente el campo queda bloqueado hasta elegir.
    const campoBloqueado = (await screen.findByLabelText(
      "Mensaje para el operador",
    )) as HTMLTextAreaElement;
    expect(campoBloqueado.value).toBe("Aviso uno");
    expect(campoBloqueado.disabled).toBe(true);

    await usuario.click(screen.getByRole("button", { name: "Reintentar" }));
    expect(await screen.findByRole("link", { name: "Abrir WhatsApp" })).toBeTruthy();
    expect(escenario.intentos).toBe(2);
    expect(escenario.claves[1]).toBe(escenario.claves[0]);
    expect(escenario.claves[0]).toBeTruthy();
  });

  it("R11/H2: tras cancelar a medio envío, «Empezar otro» descarta la clave y el cuerpo inciertos", async () => {
    vi.stubGlobal("open", vi.fn());
    const escenario = escenarioCancelacion();
    const { api } = apiFalsa({ alAvisar: escenario.alAvisar });
    montar(api);
    const usuario = await abrirDialogo();
    const campo = await campoListo();
    await usuario.type(campo, "Aviso uno");
    await usuario.click(screen.getByRole("button", { name: "Enviar aviso" }));
    await waitFor(() => expect(escenario.intentos).toBe(1));
    await usuario.click(screen.getByRole("button", { name: "Cancelar" }));
    await waitFor(() => expect(escenario.senal?.aborted).toBe(true));

    await usuario.click(screen.getByRole("button", { name: "Avisar al operador por WhatsApp" }));
    expect(await screen.findByText(/pudo haberse registrado/)).toBeTruthy();
    await usuario.click(screen.getByRole("button", { name: "Empezar otro" }));
    expect(screen.queryByText(/pudo haberse registrado/)).toBeNull();

    fireEvent.change(campo, { target: { value: "Aviso dos" } });
    await usuario.click(screen.getByRole("button", { name: "Enviar aviso" }));
    expect(await screen.findByRole("link", { name: "Abrir WhatsApp" })).toBeTruthy();
    expect(escenario.intentos).toBe(2);
    expect(escenario.claves[1]).not.toBe(escenario.claves[0]);
  });
});
