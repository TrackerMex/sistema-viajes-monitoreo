import { useRef, useState } from "react";
import { PauseCircle, WifiOff } from "lucide-react";
import type { UnidadSeguimientoVivo } from "../api/mapa";
import { estadoEnVivo } from "../dominio/estadoEnVivo";
import { textoEta } from "../dominio/fechas";
import { kilometros } from "../dominio/kilometros";
import { estadoViaje } from "../dominio/estados";
import { antiguedad, formatearFechaHora, hora } from "../dominio/fechas";
import { rutaDeTramo, tramoEnCurso, type Tramo, type Viaje } from "../dominio/viajes";
import { Avatar } from "./Avatar";
import { ChipEstado } from "./ChipEstado";
import { Dialogo } from "./Dialogo";
import { EnlaceBoton } from "./EnlaceBoton";
import { LineaAvance } from "./LineaAvance";
import { Tarjeta } from "./Tarjeta";

function FichaUnidad({ viaje }: { viaje: Viaje }) {
  const [abierta, abrir] = useState(false);
  const boton = useRef<HTMLButtonElement>(null);
  return (
    <>
      <button
        ref={boton}
        type="button"
        className="mx-auto min-h-11 w-full max-w-lg rounded-campo hover:bg-control focus-visible:foco"
        aria-label={"Ver ficha de la unidad " + viaje.economico}
        onClick={() => abrir(true)}
      >
        <img alt="" src="/tracto.webp" width={1280} height={503} className="h-auto w-full" />
      </button>
      <Dialogo
        titulo={"Unidad " + viaje.economico}
        abierto={abierta}
        alCambiar={abrir}
        devolverFoco={boton}
      >
        <p>Operador · {viaje.operador || "Sin asignar"}</p>
        {viaje.placas && <p>Placas · {viaje.placas}</p>}
        {viaje.equipos && <p>Equipos · {viaje.equipos}</p>}
      </Dialogo>
    </>
  );
}

function validacionManual(tramo: Tramo | undefined, ahora: Date) {
  const fecha = tramo?.gps_timestamp;
  const estado = tramo?.gps_estado?.trim();
  if (!fecha && !estado) return "Sin validación GPS";

  const edad = antiguedad(fecha, ahora);
  const momento =
    fecha && Number.isFinite(Date.parse(fecha))
      ? formatearFechaHora(fecha) + (edad ? " (" + edad + ")" : "")
      : "sin hora registrada";

  // El PHP también guardaba texto libre. Las listas y mapas se leen en el formulario.
  const textoAnterior =
    estado && !estado.startsWith("[") && !estado.startsWith("{") ? " · " + estado : "";
  return "Última validación manual de GPS " + momento + textoAnterior;
}

export function TarjetaViajeDestacado({
  viaje,
  ahora,
  folioComoEnlace,
  enVivo,
  alertasActivas,
}: {
  viaje: Viaje;
  ahora: Date;
  folioComoEnlace: boolean;
  /** Posición y ETA en vivo de este viaje (R12); sin ella manda lo manual. */
  enVivo?: UnidadSeguimientoVivo | null | undefined;
  /** Alertas activas del motor para este viaje (R16); sin dato, 0. */
  alertasActivas?: number | undefined;
}) {
  const tramo = tramoEnCurso(viaje.tramos);
  // El agregado puede excluir cancelados y la papelera deja huecos en la numeración.
  const visibles = viaje.tramos ?? [];
  const total = folioComoEnlace ? viaje.total_tramos : visibles.length;
  const numeracionContinua = visibles.every((t, i) => t.tramo_numero === i + 1);
  const cantidad = total === 1 ? "1 tramo visible" : total + " tramos visibles";
  const estado = estadoViaje(viaje, tramo, ahora, undefined, 30, alertasActivas ?? 0);
  return (
    <Tarjeta aria-label="Viaje destacado" className="wrap-break-word">
      <div className="flex flex-wrap items-center justify-between gap-2">
        {folioComoEnlace ? (
          <EnlaceBoton variante="enlace" className="px-0" to={"/viajes/" + viaje.id}>
            {viaje.folio} · Ver viaje
          </EnlaceBoton>
        ) : (
          <span className="min-w-0 text-cuerpo-chico font-medium wrap-anywhere">
            <span>{viaje.folio}</span> · {viaje.economico} · {viaje.placas || "Sin placas"}
          </span>
        )}
        <ChipEstado tono={estado.tono} icono={estado.icono}>
          {estado.texto}
        </ChipEstado>
      </div>
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="min-w-0">
          <h2 className="text-titulo-tarjeta">{rutaDeTramo(tramo)}</h2>
          <p className="text-cuerpo-chico text-texto-2">
            {viaje.cliente_nombre}
            {tramo &&
              " · Tramo " +
                tramo.tramo_numero +
                (numeracionContinua ? " de " + total : " · " + cantidad)}
          </p>
        </div>
        {tramo?.descarga_programada && (
          <div className="flex items-center gap-2 sm:flex-col sm:items-end sm:gap-0">
            <span className="text-cuerpo-chico text-texto-2">Cita</span>
            <span className="text-hora">{hora(tramo.descarga_programada)}</span>
          </div>
        )}
      </div>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex min-w-0 items-center gap-2 rounded-chip bg-fondo p-2 text-cuerpo-chico font-medium shadow-flotante">
          <Avatar nombre={viaje.operador ?? ""} decorativo />
          <span className="min-w-0">{viaje.operador || "Sin operador asignado"}</span>
        </div>
        <div className="flex min-w-0 flex-col gap-1 text-cuerpo-chico text-neutro sm:items-end">
          {enVivo?.gps &&
          estadoEnVivo(enVivo.gps, enVivo.con_retraso, ahora).texto !== "Sin GPS" ? (
            <>
              <span className="flex w-fit items-center gap-2 rounded-chip bg-fondo p-2 shadow-flotante tabular-nums">
                <span>{Math.round(enVivo.gps.velocidad)} km/h</span>
                {enVivo.gps.detenido ? (
                  <span className="flex items-center gap-1">
                    <PauseCircle aria-hidden="true" className="size-4 shrink-0" />
                    Detenido
                  </span>
                ) : null}
              </span>
              {enVivo.eta || enVivo.km_restantes != null ? (
                <span className="wrap-anywhere tabular-nums">
                  {enVivo.eta ? `ETA ${textoEta(enVivo.eta, ahora)}` : null}
                  {enVivo.eta && enVivo.km_restantes != null ? " · " : null}
                  {enVivo.km_restantes != null
                    ? `${kilometros(enVivo.km_restantes)} km restantes`
                    : null}
                </span>
              ) : null}
            </>
          ) : (
            <>
              <span className="flex w-fit items-center gap-2 rounded-chip bg-fondo p-2 shadow-flotante">
                <WifiOff aria-hidden="true" className="size-4 shrink-0" />
                Sin GPS
              </span>
              {enVivo?.gps ? (
                <span className="wrap-anywhere">
                  Último reporte {formatearFechaHora(enVivo.gps.ts)}
                  {antiguedad(enVivo.gps.ts, ahora) ? ` (${antiguedad(enVivo.gps.ts, ahora)})` : ""}
                </span>
              ) : null}
            </>
          )}
          <span className="wrap-anywhere">{validacionManual(tramo, ahora)}</span>
        </div>
      </div>
      <FichaUnidad viaje={viaje} />
      {tramo && <LineaAvance tramo={tramo} economico={viaje.economico} />}
    </Tarjeta>
  );
}
