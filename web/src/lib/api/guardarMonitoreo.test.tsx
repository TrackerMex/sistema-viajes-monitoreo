// @vitest-environment happy-dom
// migracion-escritura-monitoreo, R7, R34-R39: useGuardarMonitoreo sobre el
// contrato regenerado (endpoints tipados, cabeceras requeridas).
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, cleanup, render, renderHook, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ReactNode } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { ClienteApi } from "../auth/api";
import { BitacoraViaje } from "../ui/BitacoraViaje";
import { ErrorDeApi } from "./cliente";
import { useGuardarMonitoreo } from "./guardarMonitoreo";

afterEach(cleanup);

const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

function clienteFalso() {
  const PATCH = vi.fn(async () => ({ data: { ok: true } }));
  const PUT = vi.fn(async () => ({ data: { ok: true } }));
  const POST = vi.fn(async () => ({ data: { ok: true } }));
  const api = { PATCH, PUT, POST } as unknown as ClienteApi;
  return { api, PATCH, PUT, POST };
}

interface OpcionesDeLlamada {
  params: {
    path: Record<string, unknown>;
    header?: Record<string, string>;
  };
  body: unknown;
}

function montar(
  api: ClienteApi,
  opciones: {
    version?: string | undefined;
    tramoId?: number | undefined;
    cliente?: QueryClient;
  } = {},
) {
  const cliente = opciones.cliente ?? new QueryClient();
  cliente.setQueryData(["viaje", 7], { id: 7 });
  cliente.setQueryData(["fase"], { escritura_nativa: true });
  cliente.setQueryData(["sesion"], { id: 2 });
  const envoltorio = ({ children }: { children: ReactNode }) => (
    <QueryClientProvider client={cliente}>{children}</QueryClientProvider>
  );
  const resultado = renderHook(
    () =>
      useGuardarMonitoreo(
        api,
        7,
        "version" in opciones ? opciones.version : "v3",
        "tramoId" in opciones ? opciones.tramoId : 11,
      ),
    { wrapper: envoltorio },
  );
  return { ...resultado, cliente };
}

const llamada = (fn: ReturnType<typeof clienteFalso>["POST"], indice = 0) =>
  fn.mock.calls[indice] as unknown as [string, OpcionesDeLlamada];

const invalidada = (cliente: QueryClient, clave: unknown[]) =>
  cliente.getQueryState(clave)?.isInvalidated;

describe("R7 y R38: envío e invalidación", () => {
  it("R7: notas hace POST tipado con If-Match e Idempotency-Key, confirma e invalida sin tocar fase ni sesión", async () => {
    const { api, POST } = clienteFalso();
    const { result, cliente } = montar(api);

    const confirmado = await act(async () => result.current.guardar("notas", { texto: "Llegó" }));

    expect(confirmado).toBe(true);
    expect(POST).toHaveBeenCalledTimes(1);
    const [ruta, opciones] = llamada(POST);
    expect(ruta).toBe("/api/v2/viajes/{id}/notas");
    expect(opciones.params.path).toEqual({ id: 7 });
    expect(opciones.body).toEqual({ texto: "Llegó" });
    expect(opciones.params.header?.["If-Match"]).toBe('"v3"');
    expect(opciones.params.header?.["Idempotency-Key"]).toMatch(UUID);
    expect(result.current.exito).toBe("Nota guardada en la bitácora del viaje.");
    expect(result.current.error).toBeNull();
    expect(result.current.reintentar).toBeNull();
    expect(invalidada(cliente, ["viaje", 7])).toBe(true);
    expect(invalidada(cliente, ["fase"])).toBeFalsy();
    expect(invalidada(cliente, ["sesion"])).toBeFalsy();
  });

  it("R38: si la actualización posterior falla no repite el envío y deja actualizar para reintentar solo la consulta", async () => {
    const { api, POST } = clienteFalso();
    const { result, cliente } = montar(api);
    const espia = vi
      .spyOn(cliente, "invalidateQueries")
      .mockRejectedValueOnce(new Error("GET posterior"));

    const confirmado = await act(async () => result.current.guardar("notas", { texto: "Llegó" }));

    expect(confirmado).toBe(true);
    expect(POST).toHaveBeenCalledTimes(1);
    await act(async () => result.current.actualizar());
    expect(POST).toHaveBeenCalledTimes(1);
    espia.mockRestore();
  });
});

describe("R7: rutas y métodos por acción (contrato regenerado)", () => {
  it.each([
    [
      "seguimiento",
      "PATCH",
      "/api/v2/viajes/{id}/tramos/{tramo_id}/seguimiento",
      { id: 7, tramo_id: 11 },
    ],
    ["gps", "PUT", "/api/v2/viajes/{id}/tramos/{tramo_id}/gps", { id: 7, tramo_id: 11 }],
    ["estadoTramo", "PUT", "/api/v2/viajes/{id}/tramos/{tramo_id}/estado", { id: 7, tramo_id: 11 }],
    ["estadoViaje", "PUT", "/api/v2/viajes/{id}/estado", { id: 7 }],
    ["reaperturas", "POST", "/api/v2/viajes/{id}/reaperturas", { id: 7 }],
  ] as const)("R7: %s usa %s %s", async (accion, metodo, ruta, path) => {
    const falso = clienteFalso();
    const { result } = montar(falso.api);
    const cuerpo = { estado: "en_curso" };
    await act(async () => result.current.guardar(accion, cuerpo));
    const metodoFn = falso[metodo];
    expect(metodoFn).toHaveBeenCalledTimes(1);
    const [rutaLlamada, opciones] = llamada(metodoFn);
    expect(rutaLlamada).toBe(ruta);
    expect(opciones.params.path).toEqual(path);
    expect(opciones.body).toEqual(cuerpo);
    expect(opciones.params.header?.["If-Match"]).toBe('"v3"');
    expect(opciones.params.header?.["Idempotency-Key"]).toMatch(UUID);
  });

  it("R7: sin tramoId las acciones de tramo no envian nada", async () => {
    const { api, PATCH } = clienteFalso();
    const { result } = montar(api, { tramoId: undefined });
    const confirmado = await act(async () =>
      result.current.guardar("seguimiento", { salida_patio_real: "2026-12-16T10:00:00-06:00" }),
    );
    expect(confirmado).toBe(false);
    expect(PATCH).not.toHaveBeenCalled();
    expect(result.current.error).toBeTruthy();
  });

  it("R7: sin version no se envia (If-Match es requerida por el contrato) y con version ya entrecomillada no se duplica", async () => {
    const sin = clienteFalso();
    const a = montar(sin.api, { version: undefined });
    const confirmado = await act(async () => a.result.current.guardar("notas", { texto: "x" }));
    expect(confirmado).toBe(false);
    expect(sin.POST).not.toHaveBeenCalled();
    expect(a.result.current.error).toBeTruthy();

    const uno = clienteFalso();
    const b = montar(uno.api, { version: '"v9"' });
    await act(async () => b.result.current.guardar("notas", { texto: "x" }));
    expect(llamada(uno.POST)[1].params.header?.["If-Match"]).toBe('"v9"');
  });
});

describe("R7 y R37: conflicto, reintento idempotente y errores definitivos", () => {
  it("R37: un 409 marca conflicto, avisa recargar y no ofrece reintentar el envío", async () => {
    const falso = clienteFalso();
    falso.POST.mockRejectedValueOnce(new ErrorDeApi(409, "conflicto", "Conflicto."));
    const { result } = montar(falso.api);
    const confirmado = await act(async () => result.current.guardar("notas", { texto: "Llegó" }));
    expect(confirmado).toBe(false);
    expect(result.current.conflicto).toBe(true);
    expect(result.current.error).toBe("El viaje cambió. Revisa los datos antes de guardar.");
    expect(result.current.reintentar).toBeNull();
    expect(result.current.guardando).toBe(false);
    await act(async () => result.current.actualizar());
    expect(result.current.conflicto).toBe(false);
  });

  it("R7/R37: tras un fallo de red el reintento reutiliza la misma Idempotency-Key y el mismo cuerpo", async () => {
    const falso = clienteFalso();
    falso.POST.mockRejectedValueOnce(
      new ErrorDeApi(0, "sin_conexion", "No hubo respuesta de la API."),
    );
    const { result } = montar(falso.api);
    const confirmadoOriginal = vi.fn();
    await act(async () => {
      void result.current.guardar("notas", { texto: "Llegó" }).then(confirmadoOriginal);
    });
    expect(confirmadoOriginal).not.toHaveBeenCalled();
    expect(result.current.reintentar).not.toBeNull();
    const primera = llamada(falso.POST)[1];

    const confirmado = await act(async () => result.current.reintentar!());
    const segunda = llamada(falso.POST, 1)[1];
    expect(confirmadoOriginal).toHaveBeenCalledExactlyOnceWith(true);
    expect(confirmado).toBe(true);
    expect(falso.POST).toHaveBeenCalledTimes(2);
    expect(segunda.params.header?.["Idempotency-Key"]).toBe(
      primera.params.header?.["Idempotency-Key"],
    );
    expect(segunda.body).toEqual(primera.body);
    expect(result.current.reintentar).toBeNull();
  });

  it("R7/R36: un reintento concurrente no repite el envío ni cambia la clave", async () => {
    const falso = clienteFalso();
    falso.POST.mockRejectedValueOnce(
      new ErrorDeApi(0, "sin_conexion", "No hubo respuesta de la API."),
    );
    const { result } = montar(falso.api);
    await act(async () => {
      void result.current.guardar("notas", { texto: "Llegó" });
    });
    expect(await result.current.guardar("notas", { texto: "Otra" })).toBe(false);

    let liberar!: (valor: { data: { ok: boolean } }) => void;
    falso.POST.mockImplementationOnce(
      () => new Promise<{ data: { ok: boolean } }>((resolve) => (liberar = resolve)),
    );
    const reintentar = result.current.reintentar!;
    let promesa!: Promise<boolean>;
    act(() => {
      promesa = reintentar();
    });
    expect(result.current.guardando).toBe(true);
    const segunda = await act(async () => reintentar());
    expect(segunda).toBe(false);
    const tercera = await act(async () => result.current.guardar("notas", { texto: "Otra" }));
    expect(tercera).toBe(false);
    await act(async () => {
      liberar({ data: { ok: true } });
      await promesa;
    });
    expect(falso.POST).toHaveBeenCalledTimes(2);
    expect(llamada(falso.POST, 1)[1].params.header?.["Idempotency-Key"]).toBe(
      llamada(falso.POST, 0)[1].params.header?.["Idempotency-Key"],
    );
  });

  it("R7: un 5xx tambien se puede reintentar con la misma clave", async () => {
    const falso = clienteFalso();
    falso.PUT.mockRejectedValueOnce(
      new ErrorDeApi(503, "base_no_disponible", "Base no disponible."),
    );
    const { result } = montar(falso.api);
    await act(async () => {
      void result.current.guardar("estadoViaje", { estado: "en_curso" });
    });
    expect(result.current.conflicto).toBe(false);
    expect(result.current.reintentar).not.toBeNull();
    const primera = llamada(falso.PUT)[1];
    await act(async () => result.current.reintentar!());
    const segunda = llamada(falso.PUT, 1)[1];
    expect(segunda.params.header?.["Idempotency-Key"]).toBe(
      primera.params.header?.["Idempotency-Key"],
    );
  });

  it("R37: un 400 definitivo muestra el mensaje de la API y no ofrece reintentar", async () => {
    const falso = clienteFalso();
    falso.POST.mockRejectedValueOnce(
      new ErrorDeApi(400, "datos_invalidos", "Revisa «texto»: es obligatorio."),
    );
    const { result } = montar(falso.api);
    const confirmado = await act(async () => result.current.guardar("notas", { texto: "" }));
    expect(confirmado).toBe(false);
    expect(result.current.error).toBe("Revisa «texto»: es obligatorio.");
    expect(result.current.reintentar).toBeNull();
  });

  it("R34: un 503 solo_lectura es definitivo en este hook (el padre deshabilita por fase)", async () => {
    const falso = clienteFalso();
    falso.POST.mockRejectedValueOnce(
      new ErrorDeApi(503, "solo_lectura", "La aplicación está en modo de solo lectura."),
    );
    const { result } = montar(falso.api);
    await act(async () => result.current.guardar("notas", { texto: "Llegó" }));
    expect(result.current.error).toBe("La aplicación está en modo de solo lectura.");
    expect(result.current.reintentar).toBeNull();
  });
});

describe("R36: sin segundo envío mientras guarda", () => {
  it("R36: guardando va en true durante el envío y una segunda llamada no repite la petición", async () => {
    const falso = clienteFalso();
    let liberar!: (valor: { data: { ok: boolean } }) => void;
    falso.POST.mockImplementationOnce(
      () => new Promise<{ data: { ok: boolean } }>((resolve) => (liberar = resolve)),
    );
    const { result } = montar(falso.api);

    let promesa!: Promise<boolean>;
    act(() => {
      promesa = result.current.guardar("notas", { texto: "Llegó" });
    });
    expect(result.current.guardando).toBe(true);
    const segunda = await act(async () => result.current.guardar("notas", { texto: "Otra" }));
    expect(segunda).toBe(false);
    await act(async () => {
      liberar({ data: { ok: true } });
      await promesa;
    });
    expect(falso.POST).toHaveBeenCalledTimes(1);
    expect(result.current.guardando).toBe(false);
  });
});

it("R7 R31 R37 R38: al recuperar el 201 de una nota se cierra el diálogo y no queda un borrador duplicable", async () => {
  const falso = clienteFalso();
  const respuesta = { data: { ok: true }, response: new Response(null, { status: 201 }) };
  falso.POST.mockRejectedValueOnce(
    new ErrorDeApi(0, "sin_conexion", "No hubo respuesta de la API."),
  ).mockResolvedValueOnce(respuesta);
  const paginar = vi.fn();
  function Detalle() {
    const cambios = useGuardarMonitoreo(falso.api, 7, "v3", 11);
    return (
      <BitacoraViaje
        folio="TN-07"
        eventos={{ pagina: 2, limite: 1, total: 2, eventos: [] }}
        deshabilitado={!!cambios.reintentar || cambios.conflicto}
        guardando={cambios.guardando}
        aviso={
          cambios.error && cambios.reintentar ? (
            <button type="button" onClick={() => void cambios.reintentar?.()}>
              Reintentar
            </button>
          ) : null
        }
        alPaginar={paginar}
        alGuardar={async (texto) => {
          const ok = await cambios.guardar("notas", { texto });
          if (ok) paginar(1);
          return ok;
        }}
      />
    );
  }
  const usuario = userEvent.setup();
  render(
    <QueryClientProvider client={new QueryClient()}>
      <Detalle />
    </QueryClientProvider>,
  );
  await usuario.click(screen.getByRole("button", { name: "Añadir nota" }));
  await usuario.type(await screen.findByLabelText("Nota"), "Llegó al patio");
  await usuario.click(screen.getByRole("button", { name: "Guardar nota" }));
  const reintento = await screen.findByRole("button", { name: "Reintentar" });
  expect(screen.getByDisplayValue("Llegó al patio")).toBeTruthy();
  expect(paginar).not.toHaveBeenCalled();
  await usuario.click(reintento);
  await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  expect(paginar).toHaveBeenCalledExactlyOnceWith(1);
  expect(falso.POST).toHaveBeenCalledTimes(2);
  expect(llamada(falso.POST, 1)).toEqual(llamada(falso.POST));
  await usuario.click(screen.getByRole("button", { name: "Añadir nota" }));
  expect((screen.getByLabelText("Nota") as HTMLTextAreaElement).value).toBe("");
  expect(screen.queryByText(/No se pudo guardar la nota/)).toBeNull();
});
