// @vitest-environment happy-dom
// Aviso al operador por WhatsApp (migracion-mensajes-viaje, R11).
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ReactNode } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { ClienteApi } from "../auth/api";
import { ErrorDeApi } from "../api/cliente";
import { DialogoAvisoOperador } from "./DialogoAvisoOperador";
import { Confirmaciones } from "./Toast";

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
    if (ruta === "/api/v2/viajes/102/avisos-operador") {
      return opciones.alAvisar
        ? opciones.alAvisar(init ?? {})
        : { aviso: { id: 1 }, wa_me_url: "https://wa.me/521234567890?text=Hola" };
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
  return { api, llamadas };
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
  return render(<DialogoAvisoOperador api={api} viajeId={102} />, { wrapper: Wrapper });
}

async function abrirDialogo() {
  const usuario = userEvent.setup();
  await usuario.click(screen.getByRole("button", { name: "Avisar al operador por WhatsApp" }));
  return usuario;
}

async function campoListo(): Promise<HTMLTextAreaElement> {
  const campo = screen.getByLabelText("Mensaje para el operador") as HTMLTextAreaElement;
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
});
