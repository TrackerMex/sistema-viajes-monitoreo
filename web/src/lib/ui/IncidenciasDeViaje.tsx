// El detalle cuenta solo las abiertas (R32). El origen y los datos
// internos se reservan a monitoreo, incluso si los trae una respuesta antigua.
import { CircleAlert, CircleCheck, Hourglass } from "lucide-react";

import { ETIQUETAS_ESTADO_INCIDENCIA } from "../dominio/estados";
import { hora, formatearFechaHora } from "../dominio/fechas";
import { rutaDeTramo, type Tramo } from "../dominio/viajes";
import { ChipEstado } from "./ChipEstado";
import { Tarjeta } from "./Tarjeta";
import { Vacio } from "./Vacio";

const ESTADOS = {
  abierta: { texto: ETIQUETAS_ESTADO_INCIDENCIA.abierta!, tono: "retraso", icono: CircleAlert },
  en_seguimiento: {
    texto: ETIQUETAS_ESTADO_INCIDENCIA.en_seguimiento!,
    tono: "neutro",
    icono: Hourglass,
  },
  resuelta: { texto: ETIQUETAS_ESTADO_INCIDENCIA.resuelta!, tono: "ok", icono: CircleCheck },
} as const;

export interface PropsDeIncidenciasDeViaje {
  titulo?: string;
  tramos: Tramo[];
  /** Verdadero para roles cliente: oculta monitorista y notas internas (R8). */
  ocultarMonitorista: boolean;
}

export function IncidenciasDeViaje({
  tramos,
  ocultarMonitorista,
  titulo = "Bitácora del viaje",
}: PropsDeIncidenciasDeViaje) {
  const grupos = tramos
    .filter((tramo) => tramo.incidencias.length > 0)
    .sort((a, b) => a.tramo_numero - b.tramo_numero);
  const sinIncidencias = grupos.length === 0;
  const abiertas = grupos.reduce(
    (total, tramo) => total + tramo.incidencias.filter((i) => i.estado === "abierta").length,
    0,
  );

  return (
    <Tarjeta tono="hoja" como="section" aria-label={titulo} className="wrap-break-word">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <h2 className="text-titulo-tarjeta text-texto">{titulo}</h2>
        {!ocultarMonitorista && (
          <span className="text-cuerpo-chico text-texto-2 tabular-nums">
            {abiertas === 1 ? "1 abierta" : `${abiertas} abiertas`}
          </span>
        )}
      </div>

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
                {tramo.incidencias.map((incidencia, indice) => {
                  const estado = ESTADOS[incidencia.estado];
                  return (
                    <li key={incidencia.id ?? `${tramo.id}-${indice}`} className="flex gap-3 py-3">
                      <div className="flex min-w-0 flex-col gap-1">
                        <p className="text-cuerpo text-texto">
                          <strong>{incidencia.tipo}</strong>
                          <span className="text-texto-tenue">
                            {` · Severidad ${incidencia.severidad}`}
                          </span>
                        </p>
                        <div className="flex flex-wrap items-center gap-2">
                          {estado && (
                            <ChipEstado tono={estado.tono} icono={estado.icono}>
                              {estado.texto}
                            </ChipEstado>
                          )}
                          {!ocultarMonitorista && incidencia.importada !== undefined && (
                            <span className="text-cuerpo-chico text-texto-tenue">
                              {incidencia.importada ? "Importada" : "Registrada en Tracker"}
                            </span>
                          )}
                        </div>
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
                  );
                })}
              </ul>
            </section>
          ))}
        </div>
      )}
    </Tarjeta>
  );
}
