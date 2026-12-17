import { createFileRoute } from "@tanstack/react-router";
import { useSeguimientoVivo } from "../../lib/api/mapa";
import { useViajesPaginados } from "../../lib/api/viajes";
import { alCambiarFiltro, filtrosViajes, validarListado } from "../../lib/dominio/filtrosViajes";
import { BuscadorViajes } from "../../lib/ui/BuscadorViajes";
import { Campo } from "../../lib/ui/Campo";
import { EnlaceBoton } from "../../lib/ui/EnlaceBoton";
import { EncabezadoPagina } from "../../lib/ui/EncabezadoPagina";
import { Filtros } from "../../lib/ui/Filtros";
import { ListaViajesPaginada } from "../../lib/ui/ListaViajesPaginada";
import { Tabla } from "../../lib/ui/Tabla";
import { useAhora } from "../../lib/useAhora";

export const Route = createFileRoute("/_monitoreo/viajes/")({
  component: Viajes,
  validateSearch: validarListado,
});

function Viajes() {
  const {
    auth: { api },
    sesion,
  } = Route.useRouteContext();
  const busqueda = Route.useSearch();
  const navegar = Route.useNavigate();
  const ahora = useAhora();
  const lista = useViajesPaginados(api, busqueda);
  const vivo = useSeguimientoVivo(api);
  const etas: Record<number, string | null> | undefined = vivo.data
    ? Object.fromEntries(
        vivo.data.unidades
          .filter((u) => u.viaje_id != null)
          .map((u) => [u.viaje_id as number, u.eta ?? null]),
      )
    : undefined;
  return (
    <div className="flex min-w-0 flex-col gap-6">
      <EncabezadoPagina
        titulo="Viajes"
        miga="OPERACIÓN / VIAJES"
        herramientas={
          <>
            {sesion.rol === "admin" && (
              <EnlaceBoton variante="borde" to="/solicitudes-edicion">
                Revisar solicitudes
              </EnlaceBoton>
            )}
            <BuscadorViajes api={api} ahora={ahora} />
          </>
        }
      />
      <section aria-label="Listado de viajes" className="flex min-w-0 flex-col gap-4">
        <div className="flex min-w-0 flex-wrap items-center justify-between gap-3">
          <Filtros
            opciones={filtrosViajes}
            etiqueta="Filtrar viajes"
            valor={busqueda.filtro ?? "todos"}
            alCambiar={(valor) =>
              void navegar({ search: alCambiarFiltro(busqueda, valor), resetScroll: false })
            }
          />
          <div className="flex flex-wrap items-center gap-3">
            <Campo
              tipo="busqueda"
              etiqueta="Buscar en viajes"
              etiquetaOculta
              name="q"
              autoComplete="off"
              spellCheck={false}
              maxLength={100}
              className="sm:w-60"
              placeholder="Buscar en viajes"
              value={busqueda.q ?? ""}
              onChange={(e) =>
                void navegar({
                  search: validarListado({ ...busqueda, q: e.currentTarget.value }),
                  replace: true,
                  resetScroll: false,
                })
              }
            />
            {lista.total !== undefined && (
              <output className="text-cuerpo-chico text-texto-2 tabular-nums">
                {lista.total} viajes
              </output>
            )}
          </div>
        </div>
        <ListaViajesPaginada
          lista={lista}
          busqueda={busqueda}
          limpiar={() => void navegar({ search: {} })}
        >
          {lista.viajes.length > 0 && <Tabla viajes={lista.viajes} etas={etas} />}
        </ListaViajesPaginada>
      </section>
    </div>
  );
}
