// Bitácora global de monitoreo (pantalla-bitacora, R5–R13): ruta delgada con
// filtros sincronizados en la URL, consulta tipada a GET /api/v2/bitacora y
// buscador global ⌘K / Ctrl K.
import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { createFileRoute, useLocation } from "@tanstack/react-router";

import type { operations } from "../../lib/api/tipos";
import { esFecha, valorParaUrl } from "../../lib/dominio/filtrosViajes";
import { BitacoraGeneral, type FiltrosBitacora } from "../../lib/ui/BitacoraGeneral";
import { BuscadorViajes } from "../../lib/ui/BuscadorViajes";
import { EncabezadoPagina } from "../../lib/ui/EncabezadoPagina";
import { useAhora } from "../../lib/useAhora";

type QueryBitacora = NonNullable<operations["listar_bitacora"]["parameters"]["query"]>;

const MAX_PAGINA = 10_000;
const CINCO_MINUTOS = 5 * 60 * 1000;

function leerEnteroPositivo(valor: unknown, maximo = Number.MAX_SAFE_INTEGER): number | undefined {
  if (typeof valor === "number" && Number.isSafeInteger(valor) && valor > 0 && valor <= maximo)
    return valor;
  if (typeof valor === "string" && /^\d+$/.test(valor)) {
    const n = Number(valor);
    return Number.isSafeInteger(n) && n > 0 && n <= maximo ? n : undefined;
  }
  return undefined;
}

function leerTextoUrl(valor: unknown, maximo: number): string | number | undefined {
  const texto = typeof valor === "string" || Number.isSafeInteger(valor) ? String(valor) : "";
  const limpio = texto.trim();
  if (!limpio || Array.from(limpio).length > maximo || /\p{Cc}/u.test(limpio)) return undefined;
  return valorParaUrl(limpio);
}

export function validarBusquedaBitacora(busqueda: Record<string, unknown>): FiltrosBitacora {
  return {
    desde: esFecha(busqueda.desde) ? busqueda.desde : undefined,
    hasta: esFecha(busqueda.hasta) ? busqueda.hasta : undefined,
    folio: leerTextoUrl(busqueda.folio, 100),
    cliente: leerEnteroPositivo(busqueda.cliente),
    usuario: leerEnteroPositivo(busqueda.usuario),
    tipo: leerTextoUrl(busqueda.tipo, 80),
    pagina: leerEnteroPositivo(busqueda.pagina, MAX_PAGINA),
  };
}

function parametrosBitacora(filtros: FiltrosBitacora): QueryBitacora {
  return {
    limite: 50,
    pagina: filtros.pagina ?? 1,
    ...(filtros.desde ? { desde: filtros.desde } : {}),
    ...(filtros.hasta ? { hasta: filtros.hasta } : {}),
    ...(filtros.folio !== undefined ? { folio: String(filtros.folio) } : {}),
    ...(filtros.cliente !== undefined ? { cliente: filtros.cliente } : {}),
    ...(filtros.usuario !== undefined ? { usuario: filtros.usuario } : {}),
    ...(filtros.tipo !== undefined ? { tipo: String(filtros.tipo) } : {}),
  };
}

export const Route = createFileRoute("/_monitoreo/bitacora")({
  component: Bitacora,
  validateSearch: validarBusquedaBitacora,
});

function Bitacora() {
  const {
    auth: { api },
  } = Route.useRouteContext();
  const busqueda = Route.useSearch();
  const ubicacion = useLocation();
  const navegar = Route.useNavigate();
  const ahora = useAhora();

  const rangoInvalido = Boolean(
    busqueda.desde && busqueda.hasta && busqueda.desde > busqueda.hasta,
  );

  const consultaFacetas = useQuery({
    queryKey: ["bitacora", "facetas"],
    staleTime: CINCO_MINUTOS,
    retry: false,
    queryFn: async ({ signal }) => {
      const { data } = await api.GET("/api/v2/bitacora", {
        params: { query: { incluir_facetas: true, limite: 1 } },
        signal,
      });
      return data?.facetas;
    },
  });

  const consulta = useQuery({
    queryKey: ["bitacora", busqueda],
    enabled: !rangoInvalido,
    placeholderData: keepPreviousData,
    retry: false,
    queryFn: async ({ signal }) => {
      const { data } = await api.GET("/api/v2/bitacora", {
        params: { query: parametrosBitacora(busqueda) },
        signal,
      });
      if (!data) throw new Error("Respuesta de bitácora incompleta.");
      return data;
    },
  });

  return (
    <div className="flex min-w-0 flex-col gap-6">
      <EncabezadoPagina
        titulo="Bitácora"
        miga="OPERACIÓN / BITÁCORA"
        herramientas={<BuscadorViajes api={api} ahora={ahora} />}
      />
      <BitacoraGeneral
        datos={consulta.data}
        facetas={consultaFacetas.data}
        cargando={consulta.isPending && !rangoInvalido}
        consultando={consulta.isFetching && !rangoInvalido}
        error={consulta.error}
        filtros={busqueda}
        claveNavegacion={ubicacion.state.__TSR_index ?? ubicacion.href}
        alCambiarFiltros={(siguiente, reemplazar) =>
          void navegar({
            search: validarBusquedaBitacora(siguiente as Record<string, unknown>),
            replace: reemplazar ?? false,
            resetScroll: false,
          })
        }
        alLimpiarFiltros={() =>
          void navegar({
            search: {},
            resetScroll: false,
          })
        }
        alReintentar={() => void consulta.refetch()}
      />
    </div>
  );
}
