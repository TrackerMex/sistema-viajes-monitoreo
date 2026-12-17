// Estado en vivo de una unidad (mapa-en-vivo, 4b/2): una sola prioridad para
// todas las pantallas con mapa. Función pura: recibe `ahora` porque la
// pantalla envejece aunque no llegue otra respuesta del servidor.

export type TextoEstadoEnVivo = "Sin GPS" | "Con retraso" | "Detenido" | "En tiempo";
export type TonoEstadoEnVivo = "neutro" | "retraso" | "detenido" | "ok";

export interface EstadoEnVivo {
  texto: TextoEstadoEnVivo;
  tono: TonoEstadoEnVivo;
}

export interface PosicionEnVivo {
  ts: string;
  detenido?: boolean | undefined;
}

/** Umbral de «Sin GPS»: más de 30 minutos sin reporte (decisión N40). */
export const UMBRAL_SIN_GPS_MS = 30 * 60 * 1000;

export function estadoEnVivo(
  posicion: PosicionEnVivo | null | undefined,
  conRetraso: boolean | null | undefined,
  ahora: Date,
): EstadoEnVivo {
  if (!posicion) return { texto: "Sin GPS", tono: "neutro" };
  const instante = Date.parse(posicion.ts);
  if (!Number.isFinite(instante) || ahora.getTime() - instante > UMBRAL_SIN_GPS_MS) {
    return { texto: "Sin GPS", tono: "neutro" };
  }
  if (conRetraso) return { texto: "Con retraso", tono: "retraso" };
  if (posicion.detenido) return { texto: "Detenido", tono: "detenido" };
  return { texto: "En tiempo", tono: "ok" };
}
