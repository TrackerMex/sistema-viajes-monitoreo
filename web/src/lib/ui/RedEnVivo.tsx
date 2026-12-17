// Mapa mini «Red en vivo» de Inicio (mapa-en-vivo, R12): marcadores del
// sondeo de seguimiento con el estado en vivo único. Un refresco fallido
// conserva el mapa anterior con aviso y «Reintentar» (4b/5).
import { lazy, Suspense } from "react";

import type { ClienteApi } from "../auth/api";
import { useSeguimientoVivo, type UnidadSeguimientoVivo } from "../api/mapa";
import { estadoEnVivo } from "../dominio/estadoEnVivo";
import { useAhora } from "../useAhora";
import { Aviso } from "./Aviso";
import { Boton } from "./Boton";
import { Esqueleto } from "./Esqueleto";
import { Tarjeta } from "./Tarjeta";

const MapaTracker = lazy(() => import("./MapaTracker"));

function marcadorDeRed(unidad: UnidadSeguimientoVivo, ahora: Date) {
  const gps = unidad.gps;
  if (!gps) return undefined;
  const estado = estadoEnVivo(gps, unidad.con_retraso, ahora);
  return {
    id: unidad.unidad_id,
    unidadId: unidad.unidad_id,
    economico: unidad.economico,
    estadoTexto: estado.texto,
    tono: estado.tono,
    lat: gps.lat,
    lng: gps.lng,
  };
}

export function RedEnVivo({ api }: { api: ClienteApi }) {
  const ahora = useAhora();
  const vivo = useSeguimientoVivo(api);
  const marcadores = vivo.data
    ? vivo.data.unidades.map((u) => marcadorDeRed(u, ahora)).filter((m) => m !== undefined)
    : [];
  return (
    <Tarjeta aria-label="Red en vivo" className="wrap-break-word">
      <h2 className="text-titulo-tarjeta">Red en vivo</h2>
      {vivo.isPending && !vivo.data ? (
        <Esqueleto etiqueta="Cargando la red en vivo" className="min-h-80" />
      ) : !vivo.data ? (
        <Aviso
          tono="error"
          acciones={<Boton onClick={() => void vivo.refetch()}>Reintentar</Boton>}
        >
          No se pudo cargar la red en vivo.
        </Aviso>
      ) : (
        <>
          {vivo.error ? (
            <Aviso
              tono="error"
              acciones={<Boton onClick={() => void vivo.refetch()}>Reintentar</Boton>}
            >
              No se pudo actualizar la red en vivo. Se muestra el último dato recibido.
            </Aviso>
          ) : null}
          <Suspense fallback={<Esqueleto etiqueta="Cargando el mapa" className="min-h-80" />}>
            <MapaTracker etiqueta="Mapa de la red en vivo" altura="320px" marcadores={marcadores} />
          </Suspense>
        </>
      )}
    </Tarjeta>
  );
}
