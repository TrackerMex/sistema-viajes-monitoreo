// Solo pruebas (sistema-de-diseno): monta un componente dentro de un router en
// memoria, para los enlaces de TanStack Router (EnlaceBoton, MarcoApp).
import {
  createMemoryHistory,
  createRootRoute,
  createRoute,
  createRouter,
  Outlet,
  RouterProvider,
} from "@tanstack/react-router";
import { act, render } from "@testing-library/react";
import type { ReactNode } from "react";

export const RUTAS_DE_PRUEBA = [
  "/",
  "/inicio",
  "/despacho",
  "/seguimiento",
  "/viajes",
  "/incidencias",
  "/bitacora",
  "/kpis",
  "/informes",
  "/mis-viajes",
];

export async function montarConRouter(contenido: () => ReactNode, inicial = "/") {
  const raiz = createRootRoute({
    component: () => (
      <>
        {contenido()}
        <Outlet />
      </>
    ),
  });
  const hijas = RUTAS_DE_PRUEBA.map((path) =>
    createRoute({ getParentRoute: () => raiz, path, component: () => null }),
  );
  const router = createRouter({
    routeTree: raiz.addChildren(hijas),
    history: createMemoryHistory({ initialEntries: [inicial] }),
  });
  await act(async () => {
    render(<RouterProvider router={router} />);
    await router.load();
  });
  return router;
}
