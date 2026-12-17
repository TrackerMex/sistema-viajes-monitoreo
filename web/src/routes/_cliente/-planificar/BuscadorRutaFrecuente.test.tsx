// @vitest-environment happy-dom
// R54 y REV-H/8: al teclear no se muestra el resultado anterior como vigente,
// y al cambiar de cliente el buscador empieza de cero. Y la espera exacta de
// 300 ms entre teclas con su texto sin resultados (encargo de faltantes).
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { RutaFrecuente } from "./apiPlanificar";
import { BuscadorRutaFrecuente } from "./BuscadorRutaFrecuente";

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

const RUTA: RutaFrecuente = {
  id: 7,
  ruta: "León → Querétaro",
  origen: "Patio León",
  lugar_carga: "Planta Silao",
  destino: "Patio Querétaro",
  instrucciones: "Caseta 2",
  etiqueta: "León → Querétaro",
  veces_usada: 3,
  es_favorito: false,
  es_ruta_frecuente: false,
};

function montar(clienteId: number, alOcultar = vi.fn(async () => {})) {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  const alBuscar = vi.fn(async () => [RUTA]);
  const arbol = (id: number) => (
    <QueryClientProvider client={queryClient}>
      <BuscadorRutaFrecuente
        etiqueta="Ruta frecuente"
        clienteId={id}
        alBuscar={alBuscar}
        alElegir={vi.fn()}
        alOcultar={alOcultar}
      />
    </QueryClientProvider>
  );
  const resultado = render(arbol(clienteId));
  return {
    ...resultado,
    alBuscar,
    alOcultar,
    cambiarCliente: (id: number) => resultado.rerender(arbol(id)),
  };
}

describe("REV-H/8: buscador de ruta frecuente", () => {
  it("R54: al teclear otra búsqueda, la lista anterior entra en carga y ya no se ofrece", async () => {
    montar(2);
    fireEvent.change(screen.getByLabelText("Ruta frecuente"), { target: { value: "León" } });
    expect(await screen.findByText(/Usada 3 veces/, undefined, { timeout: 4000 })).toBeTruthy();
    fireEvent.change(screen.getByLabelText("Ruta frecuente"), { target: { value: "Silao" } });
    expect(screen.getByText("Buscando rutas…")).toBeTruthy();
    expect(screen.queryByRole("button", { name: /Usada 3 veces/ })).toBeNull();
  });

  it("R52/REV-H: al cambiar de cliente se limpia el texto y las rutas ocultas", async () => {
    const { alOcultar, cambiarCliente } = montar(2);
    fireEvent.change(screen.getByLabelText("Ruta frecuente"), { target: { value: "León" } });
    const ocultar = await screen.findByRole(
      "button",
      { name: "Ocultar la ruta León → Querétaro" },
      { timeout: 4000 },
    );
    fireEvent.click(ocultar);
    await waitFor(() => expect(alOcultar).toHaveBeenCalled());
    await waitFor(() => expect(screen.queryByRole("button", { name: /Usada 3 veces/ })).toBeNull());
    cambiarCliente(3);
    await waitFor(() =>
      expect((screen.getByLabelText("Ruta frecuente") as HTMLInputElement).value).toBe(""),
    );
    fireEvent.change(screen.getByLabelText("Ruta frecuente"), { target: { value: "León" } });
    // Para el cliente nuevo la ruta no está oculta: vuelve a salir en la lista.
    expect(await screen.findByText(/Usada 3 veces/, undefined, { timeout: 4000 })).toBeTruthy();
  });
});

describe("R54: espera de 300 ms y sin resultados", () => {
  it("R54: consulta tras 300 ms desde la última tecla, ni a los 299 ms", async () => {
    vi.useFakeTimers();
    const alBuscar = vi.fn(async () => []);
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(
      <QueryClientProvider client={queryClient}>
        <BuscadorRutaFrecuente
          etiqueta="Ruta frecuente"
          clienteId={2}
          alBuscar={alBuscar}
          alElegir={vi.fn()}
          alOcultar={vi.fn()}
        />
      </QueryClientProvider>,
    );
    const campo = screen.getByLabelText(/Ruta frecuente/);
    fireEvent.change(campo, { target: { value: "l" } });
    await vi.advanceTimersByTimeAsync(200);
    await act(async () => {});
    // Al abrir, el buscador ya consultó con "" (las guardadas); esa llamada no cuenta.
    alBuscar.mockClear();
    // Otra tecla reinicia la espera: a los 299 ms de esta última aún no consulta.
    fireEvent.change(campo, { target: { value: "le" } });
    await vi.advanceTimersByTimeAsync(299);
    await act(async () => {});
    expect(alBuscar).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(1);
    await act(async () => {});
    expect(alBuscar).toHaveBeenCalledTimes(1);
    expect(alBuscar).toHaveBeenCalledWith("le", expect.anything());
    // Deja correr los temporizadores de 0 ms con los que la consulta avisa su resultado.
    for (let i = 0; i < 5; i++) {
      await vi.advanceTimersByTimeAsync(0);
      await act(async () => {});
    }
    vi.useRealTimers();
    expect(
      await screen.findByText("No hay rutas guardadas que coincidan. Escribe la ruta a mano."),
    ).toBeTruthy();
  });
});
