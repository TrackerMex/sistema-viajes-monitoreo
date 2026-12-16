// @vitest-environment happy-dom
// R54 y REV-H/8: al teclear no se muestra el resultado anterior como vigente,
// y al cambiar de cliente el buscador empieza de cero.
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { RutaFrecuente } from "./apiPlanificar";
import { BuscadorRutaFrecuente } from "./BuscadorRutaFrecuente";

afterEach(cleanup);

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
