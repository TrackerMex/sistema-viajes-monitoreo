// migracion-escritura-monitoreo, R23, R24, R33, R35, R37–R42: Papelera de
// viajes y tramos eliminados con restauración por conjunto.
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";
import { useRef, useState } from "react";

import { useOperacion } from "../../lib/api/operacion";
import type { components } from "../../lib/api/tipos";
import type { ClienteApi } from "../../lib/auth/api";
import { formatearFechaHora } from "../../lib/dominio/fechas";
import { Aviso } from "../../lib/ui/Aviso";
import { Boton } from "../../lib/ui/Boton";
import { Dialogo } from "../../lib/ui/Dialogo";
import { EncabezadoPagina } from "../../lib/ui/EncabezadoPagina";
import { EnlaceBoton } from "../../lib/ui/EnlaceBoton";
import { ErrorDeConsulta } from "../../lib/ui/ErrorDeConsulta";
import { Esqueleto } from "../../lib/ui/Esqueleto";
import { Tarjeta } from "../../lib/ui/Tarjeta";
import { Vacio } from "../../lib/ui/Vacio";

export type ElementoPapelera = components["schemas"]["ElementoPapelera"];
export type RespuestaPapelera = components["schemas"]["PaginaPapelera"];

export const Route = createFileRoute("/_monitoreo/papelera")({
  component: Papelera,
});

function Papelera() {
  const {
    auth: { api },
  } = Route.useRouteContext();
  return <VistaPapelera api={api} />;
}

export function VistaPapelera({ api }: { api: ClienteApi }) {
  const queryClient = useQueryClient();
  const [pagina, setPagina] = useState(1);
  const [operacion, setElegido] = useState<string | null>(null);
  const focoTrigger = useRef<HTMLElement | null>(null);
  const { enviar, guardando, aviso, deshabilitado } = useOperacion(api);

  const { data, error, isPending, refetch } = useQuery({
    queryKey: ["papelera", pagina],
    queryFn: async ({ signal }) => {
      const { data } = await api.GET("/api/v2/papelera", {
        params: { query: { pagina, limite: 25 } },
        signal,
      });
      if (!data) throw new Error("Respuesta de papelera incompleta.");
      return data;
    },
  });

  const elegido =
    data?.elementos.find((el) => el.operacion === operacion && el.puede_restaurar) ?? null;
  if (operacion && !elegido && data) setElegido(null);
  const confirmarRestauracion = async () => {
    if (!elegido) return;
    const ok = await enviar(
      "POST",
      `/api/v2/papelera/${elegido.operacion}/restauraciones`,
      elegido.version,
      { operacion: elegido.operacion },
      "Elemento restaurado desde la papelera.",
    );
    if (ok) {
      setElegido(null);
      await queryClient.invalidateQueries({ queryKey: ["papelera"] });
      await queryClient.invalidateQueries({ queryKey: ["viajes"] });
    }
  };

  const elementos = data?.elementos ?? [];
  const total = data?.total ?? 0;
  const totalPaginas = Math.max(1, Math.ceil(total / (data?.limite ?? 25)));
  if (data && pagina > totalPaginas) setPagina(totalPaginas);

  return (
    <div className="flex min-w-0 flex-col gap-6">
      <EncabezadoPagina titulo="Papelera" miga="OPERACIÓN / PAPELERA" />

      {isPending ? (
        <div aria-busy="true" className="flex flex-col gap-4">
          <Esqueleto etiqueta="Cargando la papelera" className="h-28" />
          <Esqueleto etiqueta="Cargando más elementos" className="h-28" />
        </div>
      ) : error ? (
        <ErrorDeConsulta
          error={error instanceof Error ? error : new Error("Error al consultar la papelera")}
          mensaje="No se pudo cargar la lista."
          reintentar={() => void refetch()}
        />
      ) : elementos.length === 0 ? (
        <Vacio accion={<EnlaceBoton to="/viajes">Volver a Viajes</EnlaceBoton>}>
          La papelera está vacía.
        </Vacio>
      ) : (
        <section aria-label="Elementos en papelera" className="flex min-w-0 flex-col gap-4">
          <p className="text-cuerpo-chico text-texto-tenue tabular-nums">
            {total} {total === 1 ? "elemento" : "elementos"} en papelera
          </p>

          <div className="grid min-w-0 gap-4 md:grid-cols-2 xl:grid-cols-3">
            {elementos.map((el) => (
              <Tarjeta
                key={el.operacion}
                como="article"
                tono="hoja"
                className="flex flex-col gap-3"
              >
                <div className="flex min-w-0 flex-wrap items-start justify-between gap-2">
                  <div className="min-w-0">
                    <p className="text-titulo-tarjeta font-medium text-texto wrap-break-word">
                      {el.folio}
                    </p>
                    <p className="text-cuerpo-chico text-texto-2 wrap-break-word">
                      {el.cliente} · {el.economico}
                    </p>
                  </div>
                  <span className="rounded-pildora bg-control px-3 py-1 text-etiqueta font-medium text-texto-2">
                    {el.entidad === "viaje"
                      ? `Viaje (${el.estado})`
                      : `Tramo ${el.tramo_numero ?? "?"} (${el.estado})`}
                  </span>
                </div>

                <dl className="grid grid-cols-1 gap-1 text-cuerpo-chico text-texto-2">
                  <div className="flex flex-wrap gap-1">
                    <dt className="font-medium text-texto">Eliminado:</dt>
                    <dd className="tabular-nums">{formatearFechaHora(el.eliminado_at)}</dd>
                  </div>
                  {el.eliminado_por ? (
                    <div className="flex flex-wrap gap-1">
                      <dt className="font-medium text-texto">Por:</dt>
                      <dd className="wrap-break-word">{el.eliminado_por}</dd>
                    </div>
                  ) : null}
                  {el.eliminado_motivo ? (
                    <div className="flex flex-wrap gap-1">
                      <dt className="font-medium text-texto">Motivo:</dt>
                      <dd className="wrap-break-word">{el.eliminado_motivo}</dd>
                    </div>
                  ) : null}
                  <div className="flex flex-wrap gap-1">
                    <dt className="font-medium text-texto">
                      {el.tramos.length ? "Conjunto" : "Viaje importado"}
                    </dt>
                    <dd className="tabular-nums">
                      {el.total_tramos} {el.total_tramos === 1 ? "tramo" : "tramos"}
                      {el.tramos.length > 0 && (
                        <>
                          , {el.despachos.length}{" "}
                          {el.despachos.length === 1 ? "despacho" : "despachos"}
                        </>
                      )}
                    </dd>
                  </div>
                </dl>

                {!el.puede_restaurar ? (
                  <Aviso tono="info">
                    <p className="wrap-break-word">{el.bloqueo || "Requiere revisión"}</p>
                  </Aviso>
                ) : (
                  <div className="mt-auto flex justify-end pt-2">
                    <Boton
                      variante="borde"
                      disabled={deshabilitado}
                      onClick={(e) => {
                        focoTrigger.current = e.currentTarget;
                        setElegido(el.operacion);
                      }}
                    >
                      Restaurar
                    </Boton>
                  </div>
                )}
              </Tarjeta>
            ))}
          </div>

          {totalPaginas > 1 ? (
            <div className="flex flex-wrap items-center justify-between gap-3 pt-2">
              <Boton
                variante="borde"
                disabled={pagina <= 1}
                onClick={() => setPagina((p) => Math.max(1, p - 1))}
              >
                Anterior
              </Boton>
              <span className="text-cuerpo-chico text-texto-2 tabular-nums">
                Página {pagina} de {totalPaginas}
              </span>
              <Boton
                variante="borde"
                disabled={pagina >= totalPaginas}
                onClick={() => setPagina((p) => Math.min(totalPaginas, p + 1))}
              >
                Siguiente
              </Boton>
            </div>
          ) : null}
        </section>
      )}

      <Dialogo
        titulo="Restaurar desde la papelera"
        abierto={elegido !== null}
        alCambiar={(abierto) => {
          if (!abierto && !guardando) setElegido(null);
        }}
        devolverFoco={focoTrigger}
      >
        {elegido ? (
          <div className="flex min-w-0 flex-col gap-4">
            <p className="text-cuerpo text-texto wrap-break-word">
              Se restaurará {elegido.folio} ({elegido.cliente}) junto con {elegido.tramos.length}{" "}
              {elegido.tramos.length === 1 ? "tramo" : "tramos"} y {elegido.despachos.length}{" "}
              {elegido.despachos.length === 1 ? "despacho" : "despachos"} de esta operación.
            </p>
            <Aviso tono="info">
              <p className="wrap-break-word">
                Cualquier enlace público revocado al eliminar permanecerá revocado.
              </p>
            </Aviso>

            {aviso}

            <div className="flex flex-wrap justify-end gap-3 pt-2">
              <Boton variante="borde" disabled={guardando} onClick={() => setElegido(null)}>
                Cancelar
              </Boton>
              <Boton
                variante="principal"
                disabled={deshabilitado && !guardando}
                cargando={guardando}
                onClick={() => void confirmarRestauracion()}
              >
                Confirmar restauración
              </Boton>
            </div>
          </div>
        ) : null}
      </Dialogo>
    </div>
  );
}
