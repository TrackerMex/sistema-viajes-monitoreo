import type { ReactNode } from "react";
import type { useViajesPaginados } from "../api/viajes";
import { ErrorDeApi } from "../auth/api";
import type { BusquedaViajes } from "../dominio/filtrosViajes";
import { Aviso } from "./Aviso";
import { Boton } from "./Boton";
import { Esqueleto } from "./Esqueleto";
import { Vacio } from "./Vacio";

interface Props {
  lista: ReturnType<typeof useViajesPaginados>;
  busqueda: BusquedaViajes;
  limpiar: () => void;
  cola?: boolean;
  portal?: boolean;
  children: ReactNode;
}

function contexto(b: BusquedaViajes, cola: boolean) {
  const clientes = b.clientes || b.cliente_id;
  return [
    clientes && "Clientes " + clientes,
    b.desde && "Desde " + b.desde,
    b.hasta && "Hasta " + b.hasta,
    cola && b.q !== undefined && "Búsqueda «" + b.q + "»",
    b.estado &&
      { en_curso: "En curso", completado: "Completados", planificado: "Programados" }[b.estado],
    b.solo_activos && "Activos",
    b.con_incidencias && "Con incidencias",
  ]
    .filter(Boolean)
    .join(" · ");
}

export function ListaViajesPaginada({
  lista,
  busqueda,
  limpiar,
  cola = false,
  portal = false,
  children,
}: Props) {
  const { consulta, viajes, filtrado } = lista;
  const { error, isPending, isError, hasNextPage, isFetchNextPageError, isFetchingNextPage } =
    consulta;
  const adicionales = portal ? undefined : contexto(busqueda, cola);
  const restablecer = (
    <Boton variante="borde" onClick={limpiar}>
      Limpiar filtros
    </Boton>
  );
  const cargarMas = () => void consulta.fetchNextPage();
  if (isPending)
    return (
      <Esqueleto
        etiqueta={cola ? "Cargando cola de viajes" : "Cargando viajes"}
        className={cola ? "min-h-48 md:min-h-144" : "min-h-144"}
      />
    );
  if (error instanceof ErrorDeApi && error.estado === 401) return null;
  if (!isError && viajes.length === 0)
    return filtrado ? (
      <Vacio accion={restablecer}>No hay viajes que coincidan con este filtro.</Vacio>
    ) : (
      <Vacio>
        {portal
          ? "No tienes viajes programados todavía. Cuando se registre uno para tu empresa, aparecerá aquí."
          : "No hay viajes registrados todavía."}
      </Vacio>
    );
  return (
    <>
      {adicionales && (
        <div className="flex min-w-0 flex-wrap items-center gap-2 text-cuerpo-chico text-texto-2 wrap-break-word">
          <span className="min-w-0">{adicionales}</span>
          {restablecer}
        </div>
      )}
      {children}
      {isError ? (
        <Aviso
          tono="error"
          acciones={
            <Boton
              variante="borde"
              onClick={isFetchNextPageError ? cargarMas : () => void consulta.refetch()}
            >
              Reintentar
            </Boton>
          }
        >
          {portal
            ? "No pudimos cargar tus viajes. Revisa tu conexión o vuelve a intentarlo."
            : "No pudimos cargar los viajes. Revisa tu conexión o vuelve a intentarlo."}
        </Aviso>
      ) : hasNextPage ? (
        <Boton
          variante="borde"
          className="self-center"
          cargando={isFetchingNextPage}
          onClick={cargarMas}
        >
          {cola ? "Mostrar más" : "Cargar más viajes"}
        </Boton>
      ) : null}
    </>
  );
}
