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

const fechaCorta = new Intl.DateTimeFormat("sv-SE", {
  timeZone: ZONA_HORARIA,
  year: "numeric",
  month: "2-digit",
  day: "2-digit",
});
const fechaLarga = new Intl.DateTimeFormat("es-MX", {
  timeZone: ZONA_HORARIA,
  weekday: "long",
  day: "numeric",
  month: "long",
});

export function hoyEnCdmx(ahora: Date = new Date()) {
  return fechaCorta.format(ahora);
}

/** fecha_inicio es un día civil de CDMX. Convertirlo desde UTC lo
 * desplazaría al día anterior. */
export function fechaDeInicio(fecha: string): string {
  const [anio, mes, dia] = fecha.split("-");
  return dia && mes && anio ? dia + "/" + mes + "/" + anio : fecha;
}

export function hora(valor: string | Date) {
  return formatearFechaHora(valor).slice(-5);
}

export function encabezadoDeHoy(ahora: Date) {
  return (fechaLarga.format(ahora) + " · " + hora(ahora) + " h · CDMX").toUpperCase();
}

export function saludo(ahora: Date) {
  const h = Number(hora(ahora).slice(0, 2));
  if (h < 6 || h >= 19) return "Buenas noches";
  return h < 12 ? "Buenos días" : "Buenas tardes";
}

export function antiguedad(valor: string | undefined | null, ahora: Date) {
  if (!valor) return null;
  const minutos = Math.floor((ahora.getTime() - Date.parse(valor)) / 60000);
  return minutos >= 0 ? "hace " + minutos + " min" : null;
}
