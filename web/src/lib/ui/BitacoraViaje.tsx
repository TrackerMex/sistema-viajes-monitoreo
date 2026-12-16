// Bitácora del viaje de tracker (pantalla-detalle-viaje, R12 y R13): hoja en
// solo lectura con una fila por incidencia, agrupada por tramo. Sin estados
// ni acciones: el historial completo llega con migracion-escritura-monitoreo.
// Al cliente (ocultarMonitorista) se le ocultan el monitorista asignado y las
// direcciones y notas internas de la incidencia, aunque vengan en la respuesta (E3 de la API).
import { CircleAlert } from "lucide-react";

import { hora, formatearFechaHora } from "../dominio/fechas";
import { rutaDeTramo, type Tramo } from "../dominio/viajes";
import { Tarjeta } from "./Tarjeta";
import { Vacio } from "./Vacio";

export interface PropsDeBitacoraViaje {
  tramos: Tramo[];
  /** Verdadero para roles cliente: oculta monitorista y notas internas (R8). */
  ocultarMonitorista: boolean;
}

export function BitacoraViaje({ tramos, ocultarMonitorista }: PropsDeBitacoraViaje) {
  const grupos = tramos
    .filter((tramo) => tramo.incidencias.length > 0)
    .sort((a, b) => a.tramo_numero - b.tramo_numero);
  const sinIncidencias = grupos.length === 0;

  return (
    <Tarjeta tono="hoja" como="section" aria-label="Bitácora del viaje" className="wrap-break-word">
      <h2 className="text-titulo-tarjeta text-texto">Bitácora del viaje</h2>

      {sinIncidencias ? (
        <Vacio>No hay incidencias registradas en este viaje.</Vacio>
      ) : (
        <div className="flex flex-col gap-5">
          {grupos.map((tramo) => (
            <section key={tramo.id} aria-label={`Tramo ${tramo.tramo_numero}`}>
              <h3 className="text-cuerpo-chico font-semibold text-texto-2">
                {`Tramo ${tramo.tramo_numero} · ${rutaDeTramo(tramo)}`}
                {!ocultarMonitorista && tramo.operador_monitoreo ? (
                  <span className="block font-normal text-texto-tenue">
                    {`Monitorista ${tramo.operador_monitoreo}`}
                  </span>
                ) : null}
              </h3>
              <ul className="mt-2 flex flex-col divide-y divide-separador">
                {tramo.incidencias.map((incidencia, indice) => (
                  <li key={incidencia.id ?? `${tramo.id}-${indice}`} className="flex gap-3 py-3">
                    <CircleAlert
                      aria-hidden="true"
                      className="mt-0.5 size-4 shrink-0 text-texto-2"
                    />
                    <div className="flex min-w-0 flex-col gap-1">
                      <p className="text-cuerpo text-texto">
                        <strong>{incidencia.tipo}</strong>
                        <span className="text-texto-tenue">
                          {` · Severidad ${incidencia.severidad}`}
                        </span>
                      </p>
                      <p className="text-cuerpo-chico text-texto-2">
                        <time dateTime={incidencia.fecha} className="tabular-nums">
                          {formatearFechaHora(incidencia.fecha).split(" ")[0]}
                        </time>
                        {!ocultarMonitorista && incidencia.direccion ? (
                          <span>{` · ${incidencia.direccion}`}</span>
                        ) : null}
                      </p>
                      {!ocultarMonitorista && incidencia.notas?.trim() ? (
                        <p className="text-cuerpo-chico text-texto-2">{incidencia.notas}</p>
                      ) : null}
                    </div>
                    <span className="ml-auto shrink-0 text-cuerpo-chico text-texto-tenue tabular-nums">
                      {hora(incidencia.fecha)}
                    </span>
                  </li>
                ))}
              </ul>
            </section>
          ))}
        </div>
      )}
    </Tarjeta>
  );
}
