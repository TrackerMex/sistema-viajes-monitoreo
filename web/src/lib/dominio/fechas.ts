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

const formatoHora = new Intl.DateTimeFormat("es-MX", {
  timeZone: ZONA_HORARIA,
  hour: "2-digit",
  minute: "2-digit",
  hourCycle: "h23",
});

const formatoDiaClave = new Intl.DateTimeFormat("es-MX", {
  timeZone: ZONA_HORARIA,
  day: "2-digit",
  month: "2-digit",
  year: "numeric",
});

const formatoDiaMes = new Intl.DateTimeFormat("es-MX", {
  timeZone: ZONA_HORARIA,
  day: "numeric",
  month: "long",
});

function aFecha(valor: Date | string): Date {
  return typeof valor === "string" ? new Date(valor) : valor;
}

function mapaPartes(formato: Intl.DateTimeFormat, fecha: Date) {
  return new Map(formato.formatToParts(fecha).map((p) => [p.type, p.value]));
}

/**
 * Formatea un `timestamptz` (texto ISO de la API o `Date`) para mostrarlo en
 * la hora de México: `dd/mm/aaaa hh:mm`. Arma el texto con las partes para
 * no depender de los separadores que cada motor pone en `es-MX`.
 */
export function formatearFechaHora(valor: Date | string): string {
  const partes = mapaPartes(formatoFechaHora, aFecha(valor));
  const parte = (tipo: Intl.DateTimeFormatPartTypes) => partes.get(tipo) ?? "";
  return `${parte("day")}/${parte("month")}/${parte("year")} ${parte("hour")}:${parte("minute")}`;
}

/**
 * Hora legible de la última copia en `America/Mexico_City` (R22):
 * «de las HH:mm» si es del mismo día que `ahora`, o «del D de <mes> a las HH:mm» si no.
 */
export function horaDeLosDatos(instante: Date | string, ahora: Date | string): string {
  const fecha = aFecha(instante);
  const referencia = aFecha(ahora);
  const partesHora = mapaPartes(formatoHora, fecha);
  const hhmm = `${partesHora.get("hour") ?? ""}:${partesHora.get("minute") ?? ""}`;

  const claveFecha = mapaPartes(formatoDiaClave, fecha);
  const claveRef = mapaPartes(formatoDiaClave, referencia);
  const mismoDia =
    claveFecha.get("year") === claveRef.get("year") &&
    claveFecha.get("month") === claveRef.get("month") &&
    claveFecha.get("day") === claveRef.get("day");

  if (mismoDia) return `de las ${hhmm}`;

  const partesDia = mapaPartes(formatoDiaMes, fecha);
  return `del ${partesDia.get("day") ?? ""} de ${partesDia.get("month") ?? ""} a las ${hhmm}`;
}

/**
 * Antigüedad relativa respecto a `ahora` (R22): «hace menos de 1 min»,
 * «hace N min» (1–59), «hace N h» (1–23) o «hace N d». Nunca negativa.
 */
export function antiguedadDeDatos(instante: Date | string, ahora: Date | string): string {
  const diffMs = aFecha(ahora).getTime() - aFecha(instante).getTime();
  if (diffMs < 60_000) return "hace menos de 1 min";

  const minutos = Math.floor(diffMs / 60_000);
  if (minutos < 60) return `hace ${minutos} min`;

  const horas = Math.floor(minutos / 60);
  if (horas < 24) return `hace ${horas} h`;

  const dias = Math.floor(horas / 24);
  return `hace ${dias} d`;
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

/**
 * La ETA de hoy en Ciudad de México lleva solo la hora; la de otro día lleva
 * también la fecha, para que «09:15» no engañe si es mañana (4b/4).
 */
export function textoEta(eta: string, ahora: Date): string {
  const fecha = aFecha(eta);
  const soloHora = hora(fecha);
  return hoyEnCdmx(fecha) === hoyEnCdmx(ahora)
    ? soloHora
    : `${fechaDeInicio(hoyEnCdmx(fecha))} ${soloHora}`;
}

export function antiguedad(valor: string | undefined | null, ahora: Date) {
  if (!valor) return null;
  const minutos = Math.floor((ahora.getTime() - Date.parse(valor)) / 60000);
  return minutos >= 0 ? "hace " + minutos + " min" : null;
}
