// La captura y los avisos de cierre deben interpretar igual el formato
// del servidor y las variantes históricas del GPS manual.
import type { components } from "../api/tipos";

export type EstadoGps = "ok" | "pending" | "na";

export const CLAVES_GPS = [
  { clave: "desactivar_puerta", etiqueta: "Desactivar puertas" },
  { clave: "paro_motor", etiqueta: "Paro de motor" },
  { clave: "boton_panico", etiqueta: "Botón de pánico" },
  { clave: "motor_puerta", etiqueta: "Paro de motor de puerta" },
  { clave: "camara", etiqueta: "Cámaras" },
  { clave: "ubicacion_correcta", etiqueta: "Ubicación correcta" },
] as const;

const ALIAS_GPS: Record<string, string> = {
  camaras: "camara",
  ubicacion: "ubicacion_correcta",
  desactivar_puertas: "desactivar_puerta",
  paro_motor_puerta: "motor_puerta",
};

function estadoDe(valor: unknown): EstadoGps {
  if (valor === "ok" || valor === "pending" || valor === "na") return valor;
  if (valor === true) return "ok";
  if (valor === false) return "pending";
  if (valor !== null && typeof valor === "object") {
    const objeto = valor as Record<string, unknown>;
    if (typeof objeto.status === "string") return estadoDe(objeto.status);
    if (typeof objeto.estado === "string") return estadoDe(objeto.estado);
    if (typeof objeto.ok === "boolean") return objeto.ok ? "ok" : "pending";
  }
  return "pending";
}

export function gpsDe(
  tramo: Pick<components["schemas"]["Tramo"], "gps_estado">,
): Record<string, EstadoGps> {
  const gps: Record<string, EstadoGps> = {};
  for (const { clave } of CLAVES_GPS) gps[clave] = "pending";
  const crudo = tramo.gps_estado;
  if (!crudo) return gps;
  try {
    const leido: unknown = JSON.parse(crudo);
    const leerClave = (clave: string, valor: unknown) => {
      const canonica = ALIAS_GPS[clave] ?? clave;
      if (Object.hasOwn(gps, canonica)) gps[canonica] = estadoDe(valor);
    };
    if (Array.isArray(leido)) {
      for (const item of leido) {
        if (typeof item === "string") leerClave(item, "ok");
        else if (item !== null && typeof item === "object") {
          const objeto = item as Record<string, unknown>;
          const clave = objeto.clave ?? objeto.key;
          if (typeof clave === "string") leerClave(clave, objeto);
        }
      }
    } else if (leido !== null && typeof leido === "object") {
      for (const [clave, valor] of Object.entries(leido)) leerClave(clave, valor);
    }
  } catch {
    return gps;
  }
  return gps;
}

const CLAVES_CONOCIDAS = new Set<string>(CLAVES_GPS.map((c) => c.clave));

function esClaveGps(clave: string): boolean {
  const canonica = ALIAS_GPS[clave] ?? clave;
  return CLAVES_CONOCIDAS.has(canonica);
}

/** Indica si un texto JSON corresponde a una estructura válida de validación GPS. */
export function esJsonGpsReconocido(crudo: string): boolean {
  try {
    const leido: unknown = JSON.parse(crudo);
    if (Array.isArray(leido)) {
      if (leido.length === 0) return true;
      return leido.some((item) => {
        if (typeof item === "string") return esClaveGps(item);
        if (item !== null && typeof item === "object") {
          const clave =
            (item as Record<string, unknown>).clave ?? (item as Record<string, unknown>).key;
          return typeof clave === "string" && esClaveGps(clave);
        }
        return false;
      });
    }
    if (leido !== null && typeof leido === "object") {
      const claves = Object.keys(leido);
      return claves.length === 0 || claves.some(esClaveGps);
    }
    return false;
  } catch {
    return false;
  }
}
