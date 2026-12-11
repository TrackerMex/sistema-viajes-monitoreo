/** Zona horaria en la que el usuario ve todas las fechas (docs/conventions.md). */
export const ZONA_HORARIA = "America/Mexico_City";

const formatoFechaHora = new Intl.DateTimeFormat("es-MX", {
  timeZone: ZONA_HORARIA,
  day: "2-digit",
  month: "2-digit",
  year: "numeric",
  hour: "2-digit",
  minute: "2-digit",
  // h23: la medianoche es 00:05, no 24:05.
  hourCycle: "h23",
});

/**
 * Formatea un `timestamptz` (texto ISO de la API o `Date`) para mostrarlo en
 * la hora de México: `dd/mm/aaaa hh:mm`. Arma el texto con las partes para
 * no depender de los separadores que cada motor pone en `es-MX`.
 */
export function formatearFechaHora(valor: Date | string): string {
  const fecha = typeof valor === "string" ? new Date(valor) : valor;
  const partes = new Map(formatoFechaHora.formatToParts(fecha).map((p) => [p.type, p.value]));
  const parte = (tipo: Intl.DateTimeFormatPartTypes) => partes.get(tipo) ?? "";
  return `${parte("day")}/${parte("month")}/${parte("year")} ${parte("hour")}:${parte("minute")}`;
}
