// @vitest-environment happy-dom
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import {
  render,
  cleanup,
  fireEvent,
  screen,
  within,
  renderHook,
  act,
  waitFor,
} from "@testing-library/react";
import { type ReactNode } from "react";
import { afterEach, it, vi, expect } from "vitest";
import { ErrorDeApi, type ClienteApi } from "../auth/api";
import { EnviarPapelera } from "../ui/EnviarPapelera";
import { useOperacion } from "./operacion";

afterEach(cleanup);

function conFase(peticion: ReturnType<typeof vi.fn>): ClienteApi {
  return Object.assign(peticion, {
    GET: async () => ({
      data: { escritura_nativa: true, solo_lectura: false, atrasado: false, ultimo_refresco: null },
    }),
  }) as unknown as ClienteApi;
}

it("R7 R34 R36 R37: bloquea sin fase, reintenta el mismo envío tras fallo de red y evita el doble clic", async () => {
  const peticion = vi
    .fn()
    .mockRejectedValueOnce(new ErrorDeApi(0, "sin_conexion", "Sin respuesta"))
    .mockResolvedValue({ id: 2 });
  const api = conFase(peticion);
  const cliente = new QueryClient();
  const { result } = renderHook(() => useOperacion(api), {
    wrapper: ({ children }: { children: ReactNode }) => (
      <QueryClientProvider client={cliente}>{children}</QueryClientProvider>
    ),
  });
  const enviar = () =>
    result.current.enviar(
      "POST",
      "/api/v2/viajes/1/papelera",
      "version",
      { motivo: "Duplicado" },
      "En papelera",
    );
  expect(await enviar()).toBe(false);
  expect(peticion).not.toHaveBeenCalled();
  await waitFor(() => expect(result.current.deshabilitado).toBe(false));
  const confirmar = vi.fn();
  await act(async () => {
    void enviar().then(confirmar);
    expect(await enviar()).toBe(false);
  });
  expect(confirmar).not.toHaveBeenCalled();
  expect(peticion).toHaveBeenCalledTimes(1);
  await act(async () => {
    expect(await result.current.reintentar?.()).toBe(true);
  });
  expect(confirmar).toHaveBeenCalledExactlyOnceWith(true);
  expect(peticion).toHaveBeenCalledTimes(2);
  expect(peticion.mock.calls[0]).toEqual(peticion.mock.calls[1]);
  expect(peticion.mock.calls[0]?.[1].headers["If-Match"]).toBe('"version"');
  expect(result.current.deshabilitado).toBe(false);
});

it("R7 R22 R30 R37 R38: reintentar la baja cierra el diálogo y regresa a Viajes una sola vez", async () => {
  const peticion = vi
    .fn()
    .mockRejectedValueOnce(new TypeError("Red interrumpida"))
    .mockRejectedValueOnce(new ErrorDeApi(503, "base_no_disponible", "Sin respuesta"))
    .mockResolvedValue({ id: 1 });
  const cliente = new QueryClient();
  const invalidar = vi.spyOn(cliente, "invalidateQueries");
  const alEliminar = vi.fn();
  const marcas = {
    created_at: "2026-12-11T10:00:00-06:00",
    updated_at: "2026-12-11T10:00:00-06:00",
    con_retraso: false,
  };
  render(
    <QueryClientProvider client={cliente}>
      <EnviarPapelera
        api={conFase(peticion)}
        version="v1"
        alEliminar={alEliminar}
        viaje={{
          ...marcas,
          id: 1,
          folio: "V-01",
          estado: "en_curso",
          cliente_id: 1,
          cliente_nombre: "Bajío",
          unidad_id: 2,
          economico: "B-2",
          con_incidencias: false,
          es_multi_dia: false,
          fecha_inicio: "2026-12-11",
          total_tramos: 1,
          tramos_completados: 0,
        }}
        tramo={{
          ...marcas,
          id: 12,
          viaje_id: 1,
          tramo_numero: 1,
          estado: "en_curso",
          es_favorito: false,
          es_ruta_frecuente: false,
          requiere_regreso_origen: false,
          veces_usada: 0,
          incidencias: [],
        }}
      />
    </QueryClientProvider>,
  );
  const abrir = screen.getByRole("button", { name: "Enviar viaje a la papelera" });
  await waitFor(() => expect(abrir.hasAttribute("disabled")).toBe(false));
  fireEvent.click(abrir);
  const dialogo = within(await screen.findByRole("dialog"));
  fireEvent.change(dialogo.getByLabelText(/Motivo/i), { target: { value: "Duplicado" } });
  fireEvent.click(dialogo.getByRole("button", { name: "Confirmar" }));
  for (let i = 0; i < 2; i++) {
    const reintentar = await dialogo.findByRole("button", { name: "Reintentar" });
    expect(alEliminar).not.toHaveBeenCalled();
    expect(invalidar).not.toHaveBeenCalled();
    fireEvent.click(reintentar);
  }
  await waitFor(() => expect(alEliminar).toHaveBeenCalledTimes(1));
  await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  expect(peticion).toHaveBeenCalledTimes(3);
  expect(peticion.mock.calls[2]).toEqual(peticion.mock.calls[0]);
  expect(peticion.mock.calls[1]).toEqual(peticion.mock.calls[0]);
  expect(invalidar).toHaveBeenCalledWith({ queryKey: ["viaje", 1], refetchType: "none" });
  expect(invalidar).toHaveBeenCalledTimes(2);
});

it("R7 R37: un conflicto al reintentar termina el envío original sin cerrar ni repetirlo", async () => {
  const peticion = vi
    .fn()
    .mockRejectedValueOnce(new TypeError("Fallo de red"))
    .mockRejectedValueOnce(new ErrorDeApi(409, "conflicto", "Conflicto"));
  const api = conFase(peticion);
  const cliente = new QueryClient();
  const { result } = renderHook(() => useOperacion(api), {
    wrapper: ({ children }: { children: ReactNode }) => (
      <QueryClientProvider client={cliente}>{children}</QueryClientProvider>
    ),
  });
  await waitFor(() => expect(result.current.deshabilitado).toBe(false));
  const confirmar = vi.fn();
  await act(async () => {
    void result.current
      .enviar("POST", "/api/v2/viajes/1/papelera", "v1", { motivo: "Duplicado" }, "En papelera")
      .then(confirmar);
  });
  expect(confirmar).not.toHaveBeenCalled();
  await act(async () => {
    expect(await result.current.reintentar?.()).toBe(false);
  });
  expect(confirmar).toHaveBeenCalledExactlyOnceWith(false);
  expect(result.current.reintentar).toBeNull();
  expect(result.current.deshabilitado).toBe(true);
  expect(peticion).toHaveBeenCalledTimes(2);
});
