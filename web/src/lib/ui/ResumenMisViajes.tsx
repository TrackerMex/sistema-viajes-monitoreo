// Resumen del viaje seleccionado en Mis viajes (pantalla-mis-viajes, R8):
// tarjeta normal con miga, ruta del tramo activo, estado, operador, Cita y
// la línea de avance; sin tracto ni mapa y sin ETA (llega con mapa-en-vivo).
// El slot `acciones` lo pone el padre (p. ej. «Compartir seguimiento», 19).
import type { ReactNode } from "react";

import { estadoViaje } from "../dominio/estados";
import { formatearFechaHora, hora } from "../dominio/fechas";
import { rutaDeTramo, tramoEnCurso, type Tramo, type Viaje } from "../dominio/viajes";
import { Avatar } from "./Avatar";
import { Aviso } from "./Aviso";
import { ChipEstado } from "./ChipEstado";
import { LineaAvance } from "./LineaAvance";
import { Tarjeta } from "./Tarjeta";

export interface PropsDeResumenMisViajes {
  viaje: Viaje;
  ahora: Date;
  acciones?: ReactNode;
}

export function ResumenMisViajes({ viaje, ahora, acciones }: PropsDeResumenMisViajes) {
  const tramo = tramoEnCurso(viaje.tramos);
  const estado = estadoViaje(viaje, tramo, ahora);

  return (
    <Tarjeta aria-label="Resumen del viaje" className="wrap-break-word">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <span className="min-w-0 text-cuerpo-chico font-medium wrap-anywhere">
          {viaje.folio} · {viaje.economico}
        </span>
        <ChipEstado tono={estado.tono} icono={estado.icono}>
          {estado.texto}
        </ChipEstado>
      </div>
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="min-w-0">
          <h2 className="text-titulo-tarjeta">{rutaDeTramo(tramo)}</h2>
          <p className="mt-1 flex min-w-0 items-center gap-2 text-cuerpo-chico text-texto-2">
            <Avatar nombre={viaje.operador ?? ""} decorativo />
            <span className="min-w-0">{viaje.operador || "Sin operador asignado"}</span>
          </p>
        </div>

        <div className="flex items-center gap-2 sm:flex-col sm:items-end sm:gap-0">
          <span className="text-cuerpo-chico text-texto-2">Cita</span>{" "}
          <span className="text-hora tabular-nums">
            {tramo?.descarga_programada ? hora(tramo.descarga_programada) : "—"}
          </span>
        </div>
      </div>
      {tramo && <LineaAvance tramo={tramo} economico={viaje.economico} />}
      {acciones ? <div className="flex flex-wrap items-center gap-2">{acciones}</div> : null}
    </Tarjeta>
  );
}

// En lectura (E3) no llega estado. Cuando la API de escritura lo incluya
// solo se muestran los tres valores del contrato, sin inferirlos de las notas.
function EstadoDeIncidencia({ estado }: { estado: unknown }) {
  const texto =
    estado === "abierta"
      ? "Abierta"
      : estado === "en_seguimiento"
        ? "En seguimiento"
        : estado === "resuelta"
          ? "Resuelta"
          : null;
  return texto ? (
    <>
      {" "}
      · <span className="font-medium">{texto}</span>
    </>
  ) : null;
}

export function AvisoIncidenciasCliente({ tramo }: { tramo: Tramo | undefined }) {
  if (!tramo || tramo.incidencias.length === 0) return null;

  return (
    <Aviso tono="info" titulo="Incidencias del tramo">
      <ul className="flex flex-col gap-1">
        {tramo.incidencias.map((incidencia, indice) => (
          <li key={incidencia.id ?? `${tramo.id}-${indice}`}>
            {`${incidencia.tipo} · Severidad ${incidencia.severidad} · ${formatearFechaHora(incidencia.fecha)}`}
            {"estado" in incidencia && <EstadoDeIncidencia estado={incidencia.estado} />}
          </li>
        ))}
      </ul>
    </Aviso>
  );
}
