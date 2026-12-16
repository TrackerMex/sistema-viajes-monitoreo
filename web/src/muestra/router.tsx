// Router en memoria de la muestra (sistema-de-diseno, R35): EnlaceBoton y
// MarcoApp usan enlaces de TanStack Router. Sin Clerk ni API.
import {
  createMemoryHistory,
  createRootRoute,
  createRoute,
  createRouter,
  type RouterHistory,
} from "@tanstack/react-router";
import { DESTINOS_DE_MUESTRA } from "./destinos";
import { Muestra } from "./Muestra";

export { DESTINOS_DE_MUESTRA };

export function crearRouterDeMuestra(
  history: RouterHistory = createMemoryHistory({ initialEntries: ["/inicio"] }),
) {
  const raiz = createRootRoute({ component: Muestra });
  const destinos = DESTINOS_DE_MUESTRA.flat().map((destino) =>
    createRoute({ getParentRoute: () => raiz, path: destino.a, component: () => null }),
  );
  return createRouter({ routeTree: raiz.addChildren(destinos), history });
}
