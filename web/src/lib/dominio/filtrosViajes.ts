/** Opciones de la lista y equivalencia exacta con GET /viajes. */
export const filtrosViajes = [
  { valor: "todos", texto: "Todos", params: {} },
  { valor: "activos", texto: "Activos", params: { solo_activos: true } },
  { valor: "con_retraso", texto: "Con retraso", params: { con_retraso: true } },
  // Motor de reglas (R16): viajes con alerta activa y sin retraso. El
  // parámetro `en_riesgo` lo implementa la lista de viajes (parte 2 de la 18).
  { valor: "en_riesgo", texto: "En riesgo", params: { en_riesgo: true } },
  { valor: "con_incidencias", texto: "Con incidencias", params: { con_incidencias: true } },
  { valor: "programados", texto: "Programados", params: { estado: "planificado" } },
  { valor: "en_curso", texto: "En curso", params: { estado: "en_curso" } },
  { valor: "completados", texto: "Completados", params: { estado: "completado" } },
] as const;
export const filtrosCola = filtrosViajes.filter(
  ({ valor }) =>
    valor === "todos" ||
    valor === "con_retraso" ||
    valor === "en_riesgo" ||
    valor === "programados",
);

type Filtro = (typeof filtrosViajes)[number]["valor"];
export interface BusquedaViajes {
  filtro?: Filtro;
  viaje?: number;
  cliente_id?: number;
  clientes?: string | number;
  desde?: string;
  hasta?: string;
  q?: string | number;
  // Los indicadores de Inicio usan los nombres de la API. «Con retraso»
  // solo cuenta retrasados en curso, se necesitan los dos parámetros.
  estado?: "en_curso" | "completado" | "planificado";
  solo_activos?: true;
  con_retraso?: true;
  con_incidencias?: true;
  en_riesgo?: true;
}

export function clientesValidos(clientes: unknown) {
  // TanStack convierte los números de la URL y agrupa los parámetros repetidos.
  const ids =
    typeof clientes === "string" || Number.isSafeInteger(clientes) ? String(clientes) : "";
  const validos =
    /^[1-9]\d{0,18}(,[1-9]\d{0,18}){0,99}$/.test(ids) &&
    ids.split(",").every((id) => BigInt(id) <= 9223372036854775807n);
  return validos ? ids : undefined;
}

export function esFecha(valor: unknown): valor is string {
  if (typeof valor !== "string" || valor.startsWith("0000-") || !/^\d{4}-\d{2}-\d{2}$/.test(valor))
    return false;
  const fecha = new Date(valor + "T00:00:00Z");
  return Number.isFinite(fecha.getTime()) && fecha.toISOString().startsWith(valor);
}

function esId(valor: unknown): valor is number {
  return typeof valor === "number" && Number.isSafeInteger(valor) && valor > 0;
}

// TanStack entrecomilla las cadenas que parecen números. Solo cambiamos
// de tipo si volver al texto conserva todos los dígitos, incluidos ceros.
export function valorParaUrl(texto: string) {
  const numero = Number(texto);
  return Number.isSafeInteger(numero) && String(numero) === texto ? numero : texto;
}

function validar(params: Record<string, unknown>, cola: boolean) {
  // TanStack mezcla el resultado con la búsqueda original del layout.
  // Hay que sobrescribir también las claves rechazadas para que no reaparezcan.
  const resultado: BusquedaViajes = Object.fromEntries(
    Object.keys(params).map((clave) => [clave, undefined]),
  );
  const { viaje, cliente_id, desde, hasta, q, estado } = params;
  if (cola && esId(viaje)) resultado.viaje = viaje;
  const clientes = clientesValidos(params.clientes);
  if (esId(cliente_id)) resultado.cliente_id = cliente_id;
  else if (clientes) resultado.clientes = valorParaUrl(clientes);
  if (!(esFecha(desde) && esFecha(hasta) && desde > hasta)) {
    if (esFecha(desde)) resultado.desde = desde;
    if (esFecha(hasta)) resultado.hasta = hasta;
  }
  const texto = typeof q === "string" || Number.isSafeInteger(q) ? String(q) : "";
  if (texto.trim() && Array.from(texto.trim()).length <= 100 && !/\p{Cc}/u.test(texto))
    resultado.q = valorParaUrl(texto);
  const opciones = cola ? filtrosCola : filtrosViajes;
  const filtro = opciones.find(({ valor }) => valor === params.filtro);
  if (filtro) resultado.filtro = filtro.valor;
  else if (cola) {
    if (estado === "en_curso" || estado === "completado" || estado === "planificado")
      resultado.estado = estado;
    if (params.solo_activos === true) resultado.solo_activos = true;
    if (params.con_retraso === true) resultado.con_retraso = true;
    if (params.con_incidencias === true) resultado.con_incidencias = true;
    if (params.en_riesgo === true) resultado.en_riesgo = true;
  }
  return resultado;
}
export const validarCola = (params: Record<string, unknown>) => validar(params, true);
export const validarListado = (params: Record<string, unknown>) => validar(params, false);

export function alCambiarFiltro(busqueda: BusquedaViajes, valor: string) {
  const { cliente_id, clientes, desde, hasta, q } = busqueda;
  return validarListado({ cliente_id, clientes, desde, hasta, q, filtro: valor });
}

export function parametrosViajes(busqueda: BusquedaViajes) {
  const {
    cliente_id,
    clientes,
    desde,
    hasta,
    q,
    filtro,
    estado,
    solo_activos,
    con_retraso,
    con_incidencias,
    en_riesgo,
  } = busqueda;
  return {
    ...(cliente_id || clientes ? { clientes: String(cliente_id ?? clientes) } : {}),
    ...(desde ? { desde } : {}),
    ...(hasta ? { hasta } : {}),
    ...(q !== undefined ? { q: String(q).trim() } : {}),
    ...filtrosViajes.find(({ valor }) => valor === filtro)?.params,
    ...(estado ? { estado } : {}),
    ...(solo_activos ? { solo_activos } : {}),
    ...(con_retraso ? { con_retraso } : {}),
    ...(con_incidencias ? { con_incidencias } : {}),
    ...(en_riesgo ? { en_riesgo } : {}),
  };
}
