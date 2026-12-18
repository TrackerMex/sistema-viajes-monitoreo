import {
  Ban,
  CalendarDays,
  Check,
  CircleCheck,
  Clock3,
  TriangleAlert,
  Warehouse,
  WifiOff,
} from "lucide-react";
import type { Tramo, Viaje } from "./viajes";

const estados = {
  retraso: { texto: "Con retraso", tono: "retraso", icono: Clock3 },
  riesgo: { texto: "En riesgo", tono: "riesgo", icono: TriangleAlert },
  en_curso: { texto: "En tiempo", tono: "ok", icono: Check },
  pendiente: { texto: "Programado", tono: "programado", icono: CalendarDays },
  completado: { texto: "Completado", tono: "ok", icono: CircleCheck },
  cancelado: { texto: "Cancelado", tono: "neutro", icono: Ban },
  patio: { texto: "En patio", tono: "neutro", icono: Warehouse },
  sinGps: { texto: "Sin GPS", tono: "neutro", icono: WifiOff },
} as const;

/** Estados de una incidencia (`viaje_incidencias`, 0009) con su texto: la
 * única fuente para las vistas de incidencias y para la bitácora (24, B6). */
export const ETIQUETAS_ESTADO_INCIDENCIA: Record<string, string> = {
  abierta: "Abierta",
  en_seguimiento: "En seguimiento",
  resuelta: "Resuelta",
};

export function estadoTramo(tramo: Pick<Tramo, "estado" | "con_retraso">) {
  return tramo.con_retraso ? estados.retraso : estados[tramo.estado];
}

/** gps_timestamp de la lectura actual es la hora de la validación manual.
 * El reporte del proveedor (mapa-en-vivo) se recibe por separado. */
export function estadoViaje(
  viaje: Pick<Viaje, "estado" | "con_retraso">,
  tramo: Pick<Tramo, "salida_patio_real"> | undefined,
  ahora: Date,
  ultimoReporte?: Date,
  umbralMinutos = 30,
  // Motor de reglas (R16): alertas activas del viaje según el resumen del
  // motor. Sin retraso manda «En riesgo»; con retraso ya producido, manda
  // «Con retraso». Por omisión, ninguna: las pantallas que no lo piden
  // conservan su comportamiento anterior.
  alertasActivas = 0,
) {
  if (viaje.con_retraso) return estados.retraso;
  if (alertasActivas > 0 && viaje.estado !== "cancelado") return estados.riesgo;
  if (viaje.estado === "planificado") return estados.pendiente;
  if (viaje.estado !== "en_curso") return estados[viaje.estado];
  const edad = ahora.getTime() - (ultimoReporte?.getTime() ?? NaN);
  if (!(edad >= 0 && edad < umbralMinutos * 60000)) return estados.sinGps;
  return tramo?.salida_patio_real ? estados.en_curso : estados.patio;
}
