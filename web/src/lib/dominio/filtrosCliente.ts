import { hoyEnCdmx } from "./fechas";
import { validarCola, type BusquedaViajes } from "./filtrosViajes";

/** Opciones del portal del cliente (pantalla-mis-viajes, R4), como `filtrosCola`. */
export const filtrosCliente = [
  { valor: "todos", texto: "Todos" },
  { valor: "hoy", texto: "Hoy" },
  { valor: "proximos", texto: "Próximos" },
] as const;

type FiltroCliente = (typeof filtrosCliente)[number]["valor"];

export interface BusquedaPortal {
  viaje?: number;
  filtro?: FiltroCliente;
  q?: string | number;
  tramo?: number;
}

/**
 * Valida la búsqueda de `/mis-viajes` para `validateSearch`. TanStack mezcla
 * el resultado con la búsqueda original del layout, así que toda clave
 * presente en `params` nace en `undefined` y solo se conserva lo válido:
 * `viaje`, `filtro` (del portal), `q` y `tramo`. Lo demás (clientes, fechas,
 * estado,…) se rechaza siempre, aunque venga bien formado.
 */
export function validarPortal(params: Record<string, unknown>): BusquedaPortal {
  const resultado: BusquedaPortal = Object.fromEntries(
    Object.keys(params).map((clave) => [clave, undefined]),
  );
  const { viaje, q } = validarCola({ viaje: params.viaje, q: params.q });
  if (viaje !== undefined) resultado.viaje = viaje;
  if (q !== undefined) resultado.q = q;
  const { tramo, filtro } = params;
  if (typeof tramo === "number" && Number.isSafeInteger(tramo) && tramo > 0)
    resultado.tramo = tramo;
  const elegido = filtrosCliente.find(({ valor }) => valor === filtro);
  if (elegido) resultado.filtro = elegido.valor;
  return resultado;
}

/** El día siguiente a una fecha `AAAA-MM-DD` de calendario, sin tocar la zona horaria. */
function manana(fecha: string): string {
  const siguiente = new Date(fecha + "T00:00:00Z");
  siguiente.setUTCDate(siguiente.getUTCDate() + 1);
  return siguiente.toISOString().slice(0, 10);
}

/**
 * Traduce la búsqueda validada del portal a la consulta de viajes (R5):
 * `hoy` fija desde=hasta=hoy y `proximos` desde=mañana, en fechas de
 * `America/Mexico_City`. `filtro` y `tramo` no viajan a la API.
 */
export function consultaPortal(
  busqueda: ReturnType<typeof validarPortal>,
  ahora: Date,
): BusquedaViajes {
  const hoy = hoyEnCdmx(ahora);
  return {
    ...(busqueda.viaje !== undefined ? { viaje: busqueda.viaje } : {}),
    ...(busqueda.filtro === "hoy" ? { desde: hoy, hasta: hoy } : {}),
    ...(busqueda.filtro === "proximos" ? { desde: manana(hoy) } : {}),
    ...(busqueda.q !== undefined ? { q: busqueda.q } : {}),
  };
}
