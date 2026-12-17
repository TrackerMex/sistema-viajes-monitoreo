// R56 y R58: cómo se escriben los días y los horarios de Planificar.
import { ZONA_HORARIA, aRfc3339, esFechaValida } from "../../../lib/dominio/fechas";
import type { HorarioCapturado } from "../../../lib/dominio/programacion";

const formatoDiaMes = new Intl.DateTimeFormat("es-MX", {
  timeZone: ZONA_HORARIA,
  day: "numeric",
  month: "short",
});

export function diaMesCorto(instante: string): string {
  const texto = formatoDiaMes.format(new Date(instante)).replace(/\.$/, "");
  return `${texto}.`;
}

/** Una fecha capturada (`AAAA-MM-DD`) como «16 dic.». */
export function diaDeFecha(fecha: string): string {
  return esFechaValida(fecha) ? diaMesCorto(aRfc3339(fecha, "12:00")!) : "—";
}

/** «16 dic. 08:40», con «—» en lo que falte. */
export function textoDeHorario({ fecha, hora }: HorarioCapturado): string {
  return `${diaDeFecha(fecha)} ${hora.slice(0, 5) || "—"}`;
}
