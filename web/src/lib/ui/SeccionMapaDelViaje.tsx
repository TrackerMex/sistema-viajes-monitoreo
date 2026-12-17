// Sección de mapa del trayecto de un viaje con su ETA (mapa-en-vivo, R12):
// la usan Mis viajes, Despacho y el detalle del viaje. Carga `MapaTracker`
// diferido para no subir el paquete principal. Un refresco fallido conserva
// el mapa anterior con aviso y «Reintentar» (4b/5); el error a pantalla
// completa es solo para la primera carga.
import { lazy, Suspense } from "react";

import type { ClienteApi } from "../auth/api";
import { useMapaDeViaje, type RespuestaMapaViaje } from "../api/mapa";
import { estadoEnVivo } from "../dominio/estadoEnVivo";
import { textoEta } from "../dominio/fechas";
import { kilometros } from "../dominio/kilometros";
import { useAhora } from "../useAhora";
import { Aviso } from "./Aviso";
import { Boton } from "./Boton";
import { Esqueleto } from "./Esqueleto";

const MapaTracker = lazy(() => import("./MapaTracker"));

function marcadorDeMapa(datos: RespuestaMapaViaje, ahora: Date) {
  if (!datos.gps) return undefined;
  const estado = estadoEnVivo(datos.gps, datos.con_retraso, ahora);
  return {
    id: datos.viaje_id,
    economico: datos.economico,
    estadoTexto: estado.texto,
    tono: estado.tono,
    lat: datos.gps.lat,
    lng: datos.gps.lng,
  };
}

/**
 * Mapa del trayecto de un viaje con su ETA (R12): comparte el sondeo de
 * `useMapaDeViaje` y carga `MapaTracker` diferido.
 */
export function SeccionMapaDelViaje({
  api,
  viajeId,
  etiqueta = "Mapa del viaje",
}: {
  api: ClienteApi;
  viajeId: number;
  etiqueta?: string;
}) {
  const ahora = useAhora();
  const consulta = useMapaDeViaje(api, viajeId);
  if (consulta.isPending && !consulta.data) {
    return (
      <section aria-label={etiqueta} className="min-w-0">
        <Esqueleto etiqueta="Cargando el mapa del viaje" className="min-h-80" />
      </section>
    );
  }
  if (!consulta.data) {
    return (
      <section aria-label={etiqueta} className="min-w-0">
        <Aviso
          tono="error"
          acciones={<Boton onClick={() => void consulta.refetch()}>Reintentar</Boton>}
        >
          No se pudo cargar el mapa del viaje.
        </Aviso>
      </section>
    );
  }
  const datos = consulta.data;
  const marcador = marcadorDeMapa(datos, ahora);
  const etaTexto = datos.eta ? `ETA ${textoEta(datos.eta, ahora)}` : null;
  const kmTexto =
    datos.km_restantes != null ? `${kilometros(datos.km_restantes)} km restantes` : null;
  return (
    <section aria-label={etiqueta} className="flex min-w-0 flex-col gap-3">
      {consulta.error ? (
        <Aviso
          tono="error"
          acciones={<Boton onClick={() => void consulta.refetch()}>Reintentar</Boton>}
        >
          No se pudo actualizar el mapa del viaje. Se muestra el último dato recibido.
        </Aviso>
      ) : null}
      <Suspense fallback={<Esqueleto etiqueta="Cargando el mapa" className="min-h-80" />}>
        <MapaTracker
          etiqueta="Mapa interactivo"
          altura="360px"
          marcadores={marcador ? [marcador] : []}
          paradas={datos.paradas}
          trazaReal={datos.traza_real}
          tramoProgramado={datos.tramo_programado}
          geocodificado={datos.geocodificado}
          conRetraso={datos.con_retraso}
          mensajeSinPuntos="Este viaje todavía no tiene posición."
        />
      </Suspense>
      {etaTexto || kmTexto ? (
        <p className="text-cuerpo-chico text-texto-2 tabular-nums">
          {[etaTexto, kmTexto].filter(Boolean).join(" · ")}
        </p>
      ) : null}
    </section>
  );
}
