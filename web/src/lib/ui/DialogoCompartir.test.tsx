// @vitest-environment happy-dom
// R11–R16 (diálogo): con la API simulada por el cliente de la sesión; los
// tipos locales copian las formas de R1/R2 hasta que la parte 1 publique el
// contrato generado.
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { ErrorDeApi, type ClienteApi } from "../auth/api";
import { Confirmaciones } from "./Toast";
import { DialogoCompartir } from "./DialogoCompartir";

afterEach(cleanup);
beforeEach(() => {
  vi.stubGlobal(
    "navigator",
    Object.defineProperty(window.navigator, "clipboard", {
      configurable: true,
      value: { writeText: vi.fn(async () => {}) },
    }),
  );
});

const ENLACE = {
  url: "/s/token-secreto-123",
  mostrar_mapa: true,
  mostrar_horarios: true,
  mostrar_operador: false,
  vence_el: "2026-12-23T12:00:00-06:00",
};

interface Escenario {
  enlace?: typeof ENLACE | null;
  fase?: {
    escritura_nativa: boolean;
    solo_lectura: boolean;
    atrasado: boolean;
    ultimo_refresco: string | null;
  };
  alMutar?: (ruta: string, init: RequestInit) => Promise<unknown>;
  fallarCarga?: boolean;
}

function rutaConId(ruta: string, path?: Record<string, unknown>): string {
  let url = ruta;
  for (const [clave, valor] of Object.entries(path ?? {}))
    url = url.replace(`{${clave}}`, String(valor));
  return url;
}

function montar(escenario: Escenario = {}) {
  const mutaciones: Array<{ ruta: string; init: RequestInit }> = [];
  const peticion = vi.fn(async (ruta: string, init?: RequestInit) => {
    if (init?.method && init.method !== "GET") {
      mutaciones.push({ ruta, init });
      if (escenario.alMutar) return escenario.alMutar(ruta, init);
      return { enlace: { ...ENLACE, url: "/s/token-creado" } };
    }
    if (ruta.includes("/enlaces")) {
      if (escenario.fallarCarga) throw new ErrorDeApi(500, "error_interno", "Fallo");
      const actual = "enlace" in escenario ? escenario.enlace : ENLACE;
      if (!actual) throw new ErrorDeApi(404, "no_encontrado", "No encontramos ese enlace.");
      return { enlace: actual };
    }
    throw new Error(`Ruta no simulada: ${ruta}`);
  });
  const api = Object.assign(peticion, {
    GET: async (
      ruta: string,
      opciones?: { signal?: AbortSignal; params?: { path?: Record<string, unknown> } },
    ) => {
      if (ruta === "/api/v2/fase")
        return {
          data: escenario.fase ?? {
            escritura_nativa: true,
            solo_lectura: false,
            atrasado: false,
            ultimo_refresco: null,
          },
        };
      return {
        data: await peticion(ruta, opciones?.signal ? { signal: opciones.signal } : undefined),
      };
    },
    POST: async (
      ruta: string,
      opciones?: {
        body?: unknown;
        params?: { header?: Record<string, string>; path?: Record<string, unknown> };
      },
    ) => ({
      data: await peticion(rutaConId(ruta, opciones?.params?.path), {
        method: "POST",
        ...(opciones?.params?.header ? { headers: opciones.params.header } : {}),
        ...(opciones?.body !== undefined ? { body: JSON.stringify(opciones.body) } : {}),
      }),
    }),
    PATCH: async (
      ruta: string,
      opciones?: {
        body?: unknown;
        params?: { header?: Record<string, string>; path?: Record<string, unknown> };
      },
    ) => ({
      data: await peticion(rutaConId(ruta, opciones?.params?.path), {
        method: "PATCH",
        ...(opciones?.params?.header ? { headers: opciones.params.header } : {}),
        ...(opciones?.body !== undefined ? { body: JSON.stringify(opciones.body) } : {}),
      }),
    }),
    DELETE: async (ruta: string, opciones?: { params?: { path?: Record<string, unknown> } }) => ({
      data: await peticion(rutaConId(ruta, opciones?.params?.path), { method: "DELETE" }),
    }),
  }) as unknown as ClienteApi;
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  render(
    <QueryClientProvider client={queryClient}>
      <Confirmaciones>
        <DialogoCompartir
          api={api}
          viajeId={201}
          folio="TN-48340"
          subtitulo="TN-48340 · Patio León → Patio Querétaro"
          puedeCompartir
        />
      </Confirmaciones>
    </QueryClientProvider>,
  );
  return { mutaciones, queryClient };
}

async function abrirDialogo() {
  fireEvent.click(screen.getByRole("button", { name: "Compartir seguimiento" }));
  return within(await screen.findByRole("dialog"));
}

describe("R11: diálogo Compartir seguimiento", () => {
  it("R11: muestra título, subtítulo, enlace con Copiar, tres interruptores, vigencia y acciones", async () => {
    montar();
    const dialogo = await abrirDialogo();
    expect(dialogo.getByRole("heading", { name: "Compartir seguimiento" })).toBeTruthy();
    expect(dialogo.getByText("TN-48340 · Patio León → Patio Querétaro")).toBeTruthy();
    const enlace = (await dialogo.findByLabelText(/Enlace público/)) as HTMLInputElement;
    expect(enlace.value).toContain("/s/token-secreto-123");
    expect(dialogo.getByRole("button", { name: "Copiar enlace" })).toBeTruthy();
    expect(dialogo.getByRole("switch", { name: "Mapa de la ruta" })).toBeTruthy();
    expect(dialogo.getByRole("switch", { name: "Horarios programados y reales" })).toBeTruthy();
    expect(dialogo.getByRole("switch", { name: "Nombre del operador" })).toBeTruthy();
    expect(dialogo.getByLabelText(/Vigencia del enlace/)).toBeTruthy();
    expect(dialogo.getByText(/No se envían correos ni mensajes/)).toBeTruthy();
    expect(dialogo.getByRole("button", { name: "Cancelar" })).toBeTruthy();
    expect(dialogo.getByRole("button", { name: "Vista previa" })).toBeTruthy();
    expect(dialogo.getByRole("button", { name: "Guardar cambios" })).toBeTruthy();
    expect(dialogo.getByRole("button", { name: "Desactivar enlace" })).toBeTruthy();
    expect(dialogo.queryByText(/Destinatarios/)).toBeNull();
    expect(
      dialogo.getByText(
        "Ya hay un enlace activo: guardar conserva este enlace. Si lo desactivas, dejará de funcionar al instante.",
      ),
    ).toBeTruthy();
    expect(dialogo.queryByText(/desactivás/)).toBeNull();
  });

  it("R11: sin enlace, el botón principal es «Crear enlace» y no hay acciones de cambio", async () => {
    montar({ enlace: null });
    const dialogo = await abrirDialogo();
    expect(await dialogo.findByRole("button", { name: "Crear enlace" })).toBeTruthy();
    expect(dialogo.queryByRole("button", { name: "Guardar cambios" })).toBeNull();
    expect(dialogo.queryByRole("button", { name: "Desactivar enlace" })).toBeNull();
  });

  it("R11/R12: crear manda POST con clave y sin If-Match, avisa y muestra el enlace", async () => {
    const escenario: Escenario = {
      enlace: null,
      alMutar: async () => {
        escenario.enlace = { ...ENLACE, url: "/s/token-creado" };
        return { enlace: escenario.enlace };
      },
    };
    const { mutaciones } = montar(escenario);
    const dialogo = await abrirDialogo();
    const usuario = userEvent.setup();
    await usuario.click(await dialogo.findByRole("switch", { name: "Nombre del operador" }));
    fireEvent.change(dialogo.getByLabelText(/Vigencia del enlace/), {
      target: { value: "7d" },
    });
    fireEvent.click(dialogo.getByRole("button", { name: "Crear enlace" }));
    await waitFor(() => expect(mutaciones).toHaveLength(1));
    expect(mutaciones[0]?.ruta).toBe("/api/v2/viajes/201/enlaces");
    expect(mutaciones[0]?.init.method).toBe("POST");
    expect(JSON.parse(String(mutaciones[0]?.init.body))).toEqual({
      mostrar_mapa: true,
      mostrar_horarios: true,
      mostrar_operador: true,
      vigencia: "7d",
    });
    const cabeceras = mutaciones[0]?.init.headers as Record<string, string>;
    expect(cabeceras["Idempotency-Key"]).toMatch(/^[0-9a-f-]{36}$/);
    expect(cabeceras["If-Match"]).toBeUndefined();
    expect(
      await screen.findByText("Enlace creado. Cópialo y compártelo por tu cuenta."),
    ).toBeTruthy();
    const enlace = (await dialogo.findByLabelText(/Enlace público/)) as HTMLInputElement;
    expect(enlace.value).toContain("/s/token-creado");
  });
});

describe("R12: copiar y desactivar", () => {
  it("R12: copiar muestra «Enlace copiado.»", async () => {
    montar();
    const dialogo = await abrirDialogo();
    await dialogo.findByLabelText(/Enlace público/);
    fireEvent.click(dialogo.getByRole("button", { name: "Copiar enlace" }));
    expect(await screen.findByText("Enlace copiado.")).toBeTruthy();
    expect(navigator.clipboard.writeText).toHaveBeenCalledWith(
      expect.stringContaining("/s/token-secreto-123"),
    );
  });

  it("R12: si el portapapeles falla, selecciona el texto y dice cómo copiarlo", async () => {
    vi.mocked(navigator.clipboard.writeText).mockRejectedValueOnce(new Error("denegado"));
    montar();
    const dialogo = await abrirDialogo();
    const enlace = (await dialogo.findByLabelText(/Enlace público/)) as HTMLInputElement;
    fireEvent.click(dialogo.getByRole("button", { name: "Copiar enlace" }));
    expect(await dialogo.findByText("No se pudo copiar. Selecciónalo y usa Ctrl C.")).toBeTruthy();
    expect(enlace.selectionStart).toBe(0);
    expect(enlace.selectionEnd).toBe(enlace.value.length);
  });

  it("R12: desactivar pide confirmación y avisa que dejará de funcionar", async () => {
    const { mutaciones } = montar();
    const dialogo = await abrirDialogo();
    await dialogo.findByLabelText(/Enlace público/);
    fireEvent.click(dialogo.getByRole("button", { name: "Desactivar enlace" }));
    expect(await dialogo.findByText(/dejará de funcionar de inmediato/i)).toBeTruthy();
    fireEvent.click(dialogo.getAllByRole("button", { name: "Desactivar enlace" }).at(-1)!);
    await waitFor(() => expect(mutaciones).toHaveLength(1));
    expect(mutaciones[0]?.init.method).toBe("DELETE");
    expect(mutaciones[0]?.init.body).toBeUndefined();
    expect(await screen.findByText("Enlace desactivado.")).toBeTruthy();
  });
});

describe("R16: errores junto a donde ocurren", () => {
  it("R16: un fallo de red al crear conserva lo capturado, bloquea los campos y reintenta con la misma clave", async () => {
    let fallos = 1;
    const { mutaciones } = montar({
      enlace: null,
      alMutar: async () => {
        if (fallos-- > 0) throw new TypeError("Red caída");
        return { enlace: { ...ENLACE, url: "/s/token-creado" } };
      },
    });
    const dialogo = await abrirDialogo();
    const interruptor = await dialogo.findByRole("switch", { name: "Nombre del operador" });
    const usuario = userEvent.setup();
    await usuario.click(interruptor);
    fireEvent.click(dialogo.getByRole("button", { name: "Crear enlace" }));
    expect(await dialogo.findByText(/No se pudo crear el enlace/)).toBeTruthy();
    await waitFor(() => {
      expect(
        (dialogo.getByRole("switch", { name: "Nombre del operador" }) as HTMLElement).getAttribute(
          "aria-checked",
        ),
      ).toBe("true");
      expect(dialogo.getByRole("button", { name: "Reintentar" })).toBeTruthy();
    });
    const interruptorBloqueado = dialogo.getByRole("switch", { name: "Nombre del operador" });
    expect(
      interruptorBloqueado.hasAttribute("data-disabled") ||
        interruptorBloqueado.getAttribute("aria-disabled") === "true",
    ).toBe(true);
    expect((dialogo.getByLabelText(/Vigencia del enlace/) as HTMLSelectElement).disabled).toBe(
      true,
    );
    fireEvent.click(dialogo.getByRole("button", { name: "Reintentar" }));
    await waitFor(() => expect(mutaciones).toHaveLength(2));
    const clave = (i: number) => {
      const cabeceras = mutaciones[i]?.init.headers as Record<string, string> | undefined;
      return cabeceras?.["Idempotency-Key"];
    };
    expect(clave(0)).toBe(clave(1));
    expect(JSON.parse(String(mutaciones[1]?.init.body))).toMatchObject({
      mostrar_operador: true,
    });
  });

  it("correccion-3/R16: un 401 con el cliente real lo atiende el flujo global de sesión, sin aviso local", async () => {
    const { crearClienteApi } = await import("../auth/api");
    const alPerderLaSesion = vi.fn(async () => {});
    vi.stubGlobal(
      "fetch",
      vi.fn(async (entrada: RequestInfo | URL) => {
        const url = new URL(String(entrada instanceof Request ? entrada.url : entrada));
        if (url.pathname === "/api/v2/fase") {
          return new Response(
            JSON.stringify({
              escritura_nativa: true,
              solo_lectura: false,
              atrasado: false,
              ultimo_refresco: null,
            }),
            { status: 200, headers: { "Content-Type": "application/json" } },
          );
        }
        const metodo = entrada instanceof Request ? entrada.method : "GET";
        if (metodo === "GET") {
          return new Response(JSON.stringify({ enlace: ENLACE }), {
            status: 200,
            headers: { "Content-Type": "application/json" },
          });
        }
        return new Response(
          JSON.stringify({
            error: { code: "sin_sesion", message: "La sesión no es válida o ya venció." },
          }),
          { status: 401, headers: { "Content-Type": "application/json" } },
        );
      }),
    );
    const apiReal = crearClienteApi({
      obtenerToken: async () => "token-de-prueba",
      alPerderLaSesion,
    });
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(
      <QueryClientProvider client={queryClient}>
        <Confirmaciones>
          <DialogoCompartir
            api={apiReal}
            viajeId={201}
            folio="TN-48340"
            subtitulo="TN-48340 · Patio León → Patio Querétaro"
            puedeCompartir
          />
        </Confirmaciones>
      </QueryClientProvider>,
    );
    const dialogo = await abrirDialogo();
    await dialogo.findByLabelText(/Enlace público/);
    await userEvent
      .setup()
      .click(await dialogo.findByRole("switch", { name: "Nombre del operador" }));
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar cambios" }));
    await waitFor(() => expect(alPerderLaSesion).toHaveBeenCalled());
    expect(dialogo.queryByText("Tu sesión venció. Vuelve a entrar.")).toBeNull();
  });

  it("R16: si la carga del enlace falla, el aviso está en el diálogo con «Reintentar»", async () => {
    montar({ fallarCarga: true });
    const dialogo = await abrirDialogo();
    expect(await dialogo.findByText(/No se pudo cargar el enlace/)).toBeTruthy();
    expect(dialogo.getByRole("button", { name: "Reintentar" })).toBeTruthy();
  });
});

describe("R13/R15: interruptor, solo lectura y lector", () => {
  it("con la escritura apagada muestra el enlace vigente y no ofrece cambios", async () => {
    montar({
      fase: {
        escritura_nativa: false,
        solo_lectura: true,
        atrasado: false,
        ultimo_refresco: null,
      },
    });
    const dialogo = await abrirDialogo();
    const enlace = (await dialogo.findByLabelText(/Enlace público/)) as HTMLInputElement;
    expect(enlace.value).toContain("/s/token-secreto-123");
    expect(dialogo.queryByRole("button", { name: "Guardar cambios" })).toBeNull();
    expect(dialogo.queryByRole("button", { name: "Desactivar enlace" })).toBeNull();
    const interruptorMapa = dialogo.getByRole("switch", { name: "Mapa de la ruta" });
    expect(
      interruptorMapa.hasAttribute("data-disabled") ||
        interruptorMapa.getAttribute("aria-disabled") === "true",
    ).toBe(true);
  });

  it("correccion-3/R16: un enlace vencido no se ofrece para copiar ni vista previa", async () => {
    montar({
      enlace: { ...ENLACE, vence_el: "2020-01-01T12:00:00-06:00" },
    });
    const dialogo = await abrirDialogo();
    expect(await dialogo.findByText("Este enlace venció. Crea uno nuevo.")).toBeTruthy();
    expect(dialogo.queryByLabelText(/Enlace público/)).toBeNull();
    expect(dialogo.queryByRole("button", { name: "Copiar enlace" })).toBeNull();
    expect(dialogo.getByRole("button", { name: "Crear enlace" })).toBeTruthy();
    const vistaPrevia = dialogo.getByRole("button", { name: "Vista previa" }) as HTMLButtonElement;
    expect(vistaPrevia.disabled).toBe(true);
  });

  it("sin permiso de compartir (cliente_lector) no dibuja el botón", () => {
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    const api = Object.assign(
      vi.fn(async () => ({})),
      {
        GET: async () => ({
          data: {
            escritura_nativa: true,
            solo_lectura: false,
            atrasado: false,
            ultimo_refresco: null,
          },
        }),
      },
    ) as unknown as ClienteApi;
    render(
      <QueryClientProvider client={queryClient}>
        <DialogoCompartir
          api={api}
          viajeId={201}
          folio="TN-48340"
          subtitulo="TN-48340 · Patio León → Patio Querétaro"
          puedeCompartir={false}
        />
      </QueryClientProvider>,
    );
    expect(screen.queryByRole("button", { name: "Compartir seguimiento" })).toBeNull();
  });
});

describe("R3/R11 vigencia: solo se manda lo que la persona cambió", () => {
  const venceEn25Dias = () => new Date(Date.now() + 25 * 24 * 3_600_000).toISOString();

  it("R3: con un enlace de 30 días creado hace 25, prender un permiso manda solo ese permiso, sin vigencia", async () => {
    const { mutaciones } = montar({
      enlace: { ...ENLACE, vence_el: venceEn25Dias() },
      alMutar: async () => ({ enlace: { ...ENLACE, mostrar_operador: true } }),
    });
    const dialogo = await abrirDialogo();
    const vigencia = (await dialogo.findByLabelText(/Vigencia del enlace/)) as HTMLSelectElement;
    // Sin cambio: el plazo que falta (25 días) no es ninguna opción y el
    // selector lo dice sin inducir un cambio.
    expect(vigencia.value).toBe("");
    expect(vigencia.textContent).toContain("Sin cambio");

    const usuario = userEvent.setup();
    await usuario.click(await dialogo.findByRole("switch", { name: "Nombre del operador" }));
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar cambios" }));

    await waitFor(() => expect(mutaciones).toHaveLength(1));
    expect(mutaciones[0]?.init.method).toBe("PATCH");
    expect(JSON.parse(String(mutaciones[0]?.init.body))).toEqual({ mostrar_operador: true });
  });

  it("R12: guardar cambios muestra el Toast «Cambios guardados en el enlace.»", async () => {
    montar({
      enlace: { ...ENLACE, vence_el: venceEn25Dias() },
      alMutar: async () => ({ enlace: { ...ENLACE, mostrar_operador: true } }),
    });
    const dialogo = await abrirDialogo();
    const usuario = userEvent.setup();
    await usuario.click(await dialogo.findByRole("switch", { name: "Nombre del operador" }));
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar cambios" }));
    expect(await screen.findByText("Cambios guardados en el enlace.")).toBeTruthy();
  });

  it("R3: cambiar solo la vigencia manda solo la vigencia", async () => {
    const { mutaciones } = montar({
      enlace: { ...ENLACE, vence_el: venceEn25Dias() },
      alMutar: async () => ({ enlace: { ...ENLACE, vence_el: "2026-12-23T12:00:00-06:00" } }),
    });
    const dialogo = await abrirDialogo();
    fireEvent.change(await dialogo.findByLabelText(/Vigencia del enlace/), {
      target: { value: "7d" },
    });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar cambios" }));

    await waitFor(() => expect(mutaciones).toHaveLength(1));
    expect(JSON.parse(String(mutaciones[0]?.init.body))).toEqual({ vigencia: "7d" });
  });

  it.each([
    [400, "datos_invalidos", "Revisa «vigencia»: usa 24h, 7d o 30d."],
    [403, "sin_permiso", "Sin permiso para cambiar el enlace."],
    [404, "no_encontrado", "No encontramos ese enlace."],
    [
      409,
      "conflicto",
      "Alguien cambió estos datos mientras los editabas. Vuelve a cargarlos y revisa tus cambios.",
    ],
    [413, "cuerpo_demasiado_grande", "El cuerpo es demasiado grande."],
    [415, "tipo_no_admitido", "El tipo de contenido no es JSON."],
    [503, "solo_lectura", "La aplicación está en modo de solo lectura."],
  ] as const)(
    "R11: un %i %s al guardar muestra su mensaje junto al diálogo y conserva lo capturado",
    async (estado, codigo, mensaje) => {
      const { mutaciones } = montar({
        alMutar: async () => {
          throw new ErrorDeApi(estado, codigo, mensaje);
        },
      });
      const dialogo = await abrirDialogo();
      const usuario = userEvent.setup();
      await usuario.click(await dialogo.findByRole("switch", { name: "Nombre del operador" }));
      fireEvent.click(dialogo.getByRole("button", { name: "Guardar cambios" }));

      expect(await dialogo.findByText(mensaje)).toBeTruthy();
      await waitFor(() => expect(mutaciones).toHaveLength(1));
      // Lo capturado se conserva: el interruptor sigue prendido y el diálogo abierto.
      expect(
        dialogo.getByRole("switch", { name: "Nombre del operador" }).getAttribute("aria-checked"),
      ).toBe("true");
      expect(dialogo.getByRole("button", { name: "Guardar cambios" })).toBeTruthy();
    },
  );
});
