// Vista pública del enlace de seguimiento (19, R7–R10, R15–R18): sin sesión,
// sin Clerk y sin consultar la fase. Vive fuera de la ruta para que el
// code-splitting deje su grafo en el chunk de la ruta y no en el principal.
import { useEffect, useState } from "react";

import type { components } from "../api/tipos";
import {
  obtenerSeguimiento,
  type ResultadoPublico,
  type SeguimientoPublico,
  type TramoPublico,
} from "../api/publico";
import { estadoViaje } from "../dominio/estados";
import { Avatar } from "./Avatar";
import { Aviso } from "./Aviso";
import { Boton } from "./Boton";
import { ChipEstado } from "./ChipEstado";
import { Esqueleto } from "./Esqueleto";
import { PantallaDePaso } from "./PantallaDePaso";
import { TablaProgramadoVsReal, type TramoDeTabla } from "./TablaProgramadoVsReal";
import { Vacio } from "./Vacio";

type EstadoDeViaje = components["schemas"]["EstadoDeViaje"];

/** El tramo público aplanado a lo que lee `TablaProgramadoVsReal`. */
function aTramoDeTabla(tramo: TramoPublico): TramoDeTabla {
  return {
    tramo_numero: tramo.tramo_numero,
    ruta: tramo.ruta ?? undefined,
    origen: tramo.origen ?? undefined,
    lugar_carga: tramo.lugar_carga ?? undefined,
    destino: tramo.destino ?? undefined,
    requiere_regreso_origen: tramo.horarios?.requiere_regreso_origen ?? false,
    salida_patio: tramo.horarios?.salida_patio ?? undefined,
    cita_carga: tramo.horarios?.cita_carga ?? undefined,
    salida_carga: tramo.horarios?.salida_carga ?? undefined,
    descarga_programada: tramo.horarios?.descarga_programada ?? undefined,
    salida_patio_real: tramo.horarios?.salida_patio_real ?? undefined,
    cita_carga_real: tramo.horarios?.cita_carga_real ?? undefined,
    salida_carga_real: tramo.horarios?.salida_carga_real ?? undefined,
    descarga_real: tramo.horarios?.descarga_real ?? undefined,
    regreso_origen_programado: tramo.horarios?.regreso_origen_programado ?? undefined,
  };
}

function rutaDe(tramo: TramoPublico): string {
  if (tramo.origen && tramo.destino) return `${tramo.origen} → ${tramo.destino}`;
  return tramo.ruta || tramo.origen || tramo.destino || "Sin ruta registrada";
}

export function VistaPublica({ token }: { token: string }) {
  const [resultado, setResultado] = useState<ResultadoPublico>({ estado: "cargando" });
  const [intentos, setIntentos] = useState(0);
  const [tramoElegido, setTramoElegido] = useState<number | undefined>(undefined);

  useEffect(() => {
    const controlador = new AbortController();
    let vigente = true;
    void obtenerSeguimiento(token, controlador.signal).then((res) => {
      if (!controlador.signal.aborted && vigente) setResultado(res);
    });
    return () => {
      vigente = false;
      controlador.abort();
    };
  }, [token, intentos]);

  const viaje: SeguimientoPublico | undefined =
    resultado.estado === "listo" ? resultado.viaje : undefined;
  const estadoChip = viaje
    ? estadoViaje(
        {
          estado: (["planificado", "en_curso", "completado", "cancelado"].includes(viaje.estado)
            ? viaje.estado
            : "planificado") as EstadoDeViaje,
          con_retraso: viaje.con_retraso,
        },
        { salida_patio_real: viaje.tramos[0]?.horarios?.salida_patio_real ?? null },
        new Date(),
      )
    : null;
  const conHorarios = Boolean(viaje?.tramos[0]?.horarios);

  return (
    <>
      <title>Seguimiento del viaje</title>
      <meta name="robots" content="noindex, nofollow" />
      <meta name="referrer" content="no-referrer" />
      <PantallaDePaso>
        {resultado.estado === "cargando" ? (
          <Esqueleto etiqueta="Cargando el seguimiento" className="min-h-64" />
        ) : resultado.estado === "no_encontrado" ? (
          <Vacio>Este enlace venció o no está disponible.</Vacio>
        ) : resultado.estado === "limite" ? (
          <Aviso
            tono="error"
            acciones={
              <Boton variante="borde" onClick={() => setIntentos((n) => n + 1)}>
                Reintentar
              </Boton>
            }
          >
            Espera un minuto y vuelve a intentarlo. Puedes volver a intentarlo en {resultado.espera}{" "}
            {resultado.espera === 1 ? "segundo" : "segundos"}.
          </Aviso>
        ) : resultado.estado === "error" ? (
          <Aviso
            tono="error"
            acciones={
              <Boton variante="borde" onClick={() => setIntentos((n) => n + 1)}>
                Reintentar
              </Boton>
            }
          >
            No se pudo cargar el seguimiento. Revisa tu conexión y vuelve a intentarlo.
          </Aviso>
        ) : viaje && estadoChip ? (
          <div className="flex min-w-0 flex-col gap-5">
            <div className="flex min-w-0 flex-col gap-2">
              <div className="flex flex-wrap items-start justify-between gap-2">
                <h1 className="min-w-0 text-titulo-pagina font-medium text-texto wrap-anywhere">
                  {rutaDe(viaje.tramos[0] ?? { tramo_numero: 1 })}
                </h1>
                <ChipEstado tono={estadoChip.tono} icono={estadoChip.icono}>
                  {estadoChip.texto}
                </ChipEstado>
              </div>
              <p className="text-cuerpo-chico text-texto-2 wrap-anywhere">
                {viaje.folio} · {viaje.economico}
              </p>
              {viaje.operador?.trim() ? (
                <p className="flex min-w-0 items-center gap-2 text-cuerpo-chico text-texto-2">
                  <Avatar nombre={viaje.operador} decorativo />
                  <span className="min-w-0 wrap-anywhere">{viaje.operador}</span>
                </p>
              ) : null}
            </div>

            <Vacio>El mapa en vivo todavía no está disponible.</Vacio>

            {conHorarios ? (
              <TablaProgramadoVsReal
                tramos={viaje.tramos.map(aTramoDeTabla)}
                tramo={tramoElegido}
                alCambiar={setTramoElegido}
                ocultarMonitorista
              />
            ) : (
              <ul className="flex min-w-0 flex-col gap-2" aria-label="Ruta por tramo">
                {viaje.tramos.map((tramo) => (
                  <li key={tramo.tramo_numero} className="text-cuerpo text-texto wrap-anywhere">
                    Tramo {tramo.tramo_numero}: {rutaDe(tramo)}
                  </li>
                ))}
              </ul>
            )}
          </div>
        ) : null}
      </PantallaDePaso>
    </>
  );
}
