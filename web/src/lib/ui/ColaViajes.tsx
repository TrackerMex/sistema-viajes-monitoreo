// ColaViajes de tracker (pantalla-despacho, R4, R5, R13 y R14): la lista
// elegible de tarjetas de viaje de Despacho, reutilizable en Mis viajes.
// Cada tarjeta es un botón: al pulsarla, el padre marca ese viaje como
// seleccionado. Sin título, filtros ni paginación: eso lo pone la pantalla.
import { estadoViaje } from "../dominio/estados";
import { fechaDeInicio, hora } from "../dominio/fechas";
import { rutaDeTramo, tramoEnCurso, type Tramo, type Viaje } from "../dominio/viajes";
import { cn } from "../utils";
import { Avatar } from "./Avatar";
import { ChipEstado } from "./ChipEstado";

export interface PropsDeColaViajes {
  viajes: readonly Viaje[];
  seleccionado: number;
  alSeleccionar: (id: number) => void;
  /** Alertas activas por viaje (motor-reglas, R16); sin resumen, 0. */
  resumen?: Record<string, { activas: number }> | undefined;
}

function horaEtiquetada(viaje: Viaje, tramo: Tramo | undefined): string {
  if (tramo?.descarga_real) return "Real " + hora(tramo.descarga_real);
  const cita = tramo?.descarga_programada ?? viaje.ultima_descarga;
  return cita ? "Cita " + hora(cita) : "Sin hora registrada";
}

export function ColaViajes({ viajes, seleccionado, alSeleccionar, resumen }: PropsDeColaViajes) {
  const ahora = new Date();
  return (
    <ul className="flex flex-col gap-3 scroll-smooth motion-reduce:scroll-auto max-md:flex-row max-md:snap-x max-md:snap-mandatory max-md:overflow-x-auto max-md:pb-2">
      {viajes.map((viaje) => {
        const tramo = tramoEnCurso(viaje.tramos);
        const estado = estadoViaje(
          viaje,
          tramo,
          ahora,
          undefined,
          30,
          resumen?.[String(viaje.id)]?.activas ?? 0,
        );
        const activa = viaje.id === seleccionado;
        return (
          <li key={viaje.id} className="min-w-0 max-md:w-72 max-md:shrink-0 max-md:snap-start">
            <button
              type="button"
              aria-current={activa ? true : undefined}
              onClick={() => alSeleccionar(viaje.id)}
              className={cn(
                "flex min-h-11 w-full min-w-0 flex-col gap-2 rounded-chip border-2 p-3 text-left transition-colors motion-reduce:transition-none focus-visible:foco",
                activa
                  ? "border-acento bg-fondo"
                  : "border-transparent bg-tarjeta hover:bg-control",
              )}
            >
              <span className="flex w-full min-w-0 flex-wrap items-center justify-between gap-2">
                <span className="min-w-0 font-semibold wrap-break-word">{viaje.folio}</span>
                <ChipEstado tono={estado.tono} icono={estado.icono}>
                  {estado.texto}
                </ChipEstado>
              </span>
              <span className="min-w-0 text-cuerpo-chico text-texto-2 wrap-break-word">
                {viaje.cliente_nombre} · {fechaDeInicio(viaje.fecha_inicio)}
              </span>
              <span className="min-w-0 font-medium wrap-break-word">{rutaDeTramo(tramo)}</span>
              <span className="min-w-0 text-cuerpo-chico tabular-nums wrap-break-word">
                {horaEtiquetada(viaje, tramo)}
              </span>
              <span className="flex min-w-0 items-center gap-2">
                <Avatar nombre={viaje.operador ?? ""} decorativo />
                <span className="min-w-0 wrap-break-word">
                  {viaje.operador || "Sin operador asignado"}
                </span>
                <span className="min-w-0 text-texto-tenue wrap-break-word">{viaje.economico}</span>
              </span>
            </button>
          </li>
        );
      })}
    </ul>
  );
}
