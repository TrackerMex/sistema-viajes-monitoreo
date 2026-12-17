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

const RE_FECHA = /^\d{4}-\d{2}-\d{2}$/;
const RE_HORA = /^([01]\d|2[0-3]):[0-5]\d(:[0-5]\d)?$/;

/** ¿`HH:mm` (con segundos opcionales) cae entre 00:00 y 23:59? (REV-B/11). */
export function esHoraValida(hora: string): boolean {
  return RE_HORA.test(hora);
}

/** ¿`AAAA-MM-DD` es una fecha civil real? */
export function esFechaValida(fecha: string): boolean {
  if (!RE_FECHA.test(fecha)) return false;
  return sumarDias(fecha, 0) === fecha;
}

/** Suma días civiles a una fecha `AAAA-MM-DD` sin pasar por la zona del equipo. */
export function sumarDias(fecha: string, dias: number): string {
  const [anio, mes, dia] = fecha.split("-").map(Number);
  const copia = new Date(Date.UTC(anio ?? 0, (mes ?? 1) - 1, (dia ?? 1) + dias));
  return copia.toISOString().slice(0, 10);
}

/** Días civiles de `desde` a `hasta` (positivo si `hasta` es posterior). */
export function diferenciaDias(desde: string, hasta: string): number {
  const ms = (texto: string) => {
    const [anio, mes, dia] = texto.split("-").map(Number);
    return Date.UTC(anio ?? 0, (mes ?? 1) - 1, dia ?? 1);
  };
  return Math.round((ms(hasta) - ms(desde)) / 86_400_000);
}

const formatoDesplazamiento = new Intl.DateTimeFormat("en-US", {
  timeZone: ZONA_HORARIA,
  timeZoneName: "longOffset",
  year: "numeric",
  month: "2-digit",
  day: "2-digit",
  hour: "2-digit",
});

/**
 * Desplazamiento de America/Mexico_City en esa fecha (`-06:00`), calculado con
 * `Intl` para la fecha dada: no es un desfase fijo ni el del equipo (R53).
 * El instante de referencia es el mediodía UTC, que en CDMX cae el mismo día
 * civil tanto con -06:00 como con el -05:00 histórico.
 */
export function desplazamientoCdmx(fecha: string): string {
  const [anio, mes, dia] = fecha.split("-").map(Number);
  const referencia = new Date(Date.UTC(anio ?? 0, (mes ?? 1) - 1, dia ?? 1, 18));
  const nombre = mapaPartes(formatoDesplazamiento, referencia).get("timeZoneName") ?? "";
  const hallado = /^GMT([+-])(\d{2}):(\d{2})$/.exec(nombre);
  if (hallado) return `${hallado[1] === "-" ? "-" : "+"}${hallado[2]}:${hallado[3]}`;
  return nombre === "GMT" ? "+00:00" : "-06:00";
}

/** Arma el RFC 3339 de una fecha y hora capturadas, con la zona de la fecha. */
export function aRfc3339(fecha: string, hora: string): string | null {
  if (!esFechaValida(fecha) || !RE_HORA.test(hora)) return null;
  const conSegundos = hora.length === 5 ? `${hora}:00` : hora;
  return `${fecha}T${conSegundos}${desplazamientoCdmx(fecha)}`;
}

/** Parte un instante en fecha (`AAAA-MM-DD`) y hora (`HH:mm`) de CDMX. */
export function partesEnCdmx(instante: Date | string): { fecha: string; hora: string } {
  const fecha = aFecha(instante);
  if (Number.isNaN(fecha.getTime())) return { fecha: "", hora: "" };
  return { fecha: fechaCorta.format(fecha), hora: horaDe(fecha) };
}

function horaDe(fecha: Date): string {
  const partes = mapaPartes(formatoHora, fecha);
  return `${partes.get("hour") ?? ""}:${partes.get("minute") ?? ""}`;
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
  if (Date.parse(valor) > ahora.getTime()) return null;
  return antiguedadDeDatos(valor, ahora);
}
