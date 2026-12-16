import type { components } from "../api/tipos";
import { hora } from "./fechas";

export type Viaje = components["schemas"]["Viaje"];
export type Tramo = components["schemas"]["Tramo"];
export type KpisDeHoy = components["schemas"]["KpisDeHoy"];

export function tramoEnCurso<T extends Pick<Tramo, "estado" | "tramo_numero">>(
  tramos?: readonly T[] | null,
) {
  const ordenados = [...(tramos ?? [])].sort((a, b) => a.tramo_numero - b.tramo_numero);
  return (
    ordenados.find((t) => t.estado === "en_curso") ??
    ordenados.find((t) => t.estado === "pendiente") ??
    ordenados.at(-1)
  );
}

export function rutaDeTramo(tramo?: Tramo) {
  if (tramo?.origen && tramo.destino) return tramo.origen + " → " + tramo.destino;
  return tramo?.ruta || tramo?.origen || tramo?.destino || "Sin ruta registrada";
}

export function minutosDelDia(valor: string | Date) {
  const [h, m] = (typeof valor === "string" && valor.length === 5 ? valor : hora(valor)).split(":");
  return Number(h) * 60 + Number(m);
}

/** Con fechas completas se conservan los días. Para dos horas sin fecha se
 * elige la diferencia más corta alrededor de medianoche. */
export function diferenciaMinutos(programada: string, real: string) {
  if (programada.length !== 5)
    return Math.round((Date.parse(real) - Date.parse(programada)) / 60000);
  const delta = minutosDelDia(real) - minutosDelDia(programada);
  return delta > 720 ? delta - 1440 : delta < -720 ? delta + 1440 : delta;
}

export function conteo(valor: number, unidad: "viaje" | "tramo" | "incidencia" | "alta") {
  return valor + " " + unidad + (valor === 1 ? "" : "s");
}
