// R51, R61 y R62: qué formulario pide la dirección de /planificar. La misma
// clave decide cuándo empieza uno limpio y cuándo salir pierde lo capturado.
export type ModoPlanificar = "crear" | "duplicar" | "agregar-tramo" | "corregir";

export interface BusquedaDePlanificar {
  duplicar?: number | undefined;
  viaje?: number | undefined;
  modo?: ModoPlanificar | undefined;
}

export interface FormularioPedido {
  modo: ModoPlanificar;
  /** El viaje que se copia, se corrige o al que se le agrega un tramo. */
  viajeId: number | undefined;
}

function numeroPositivo(valor: unknown): number | undefined {
  const numero = typeof valor === "string" ? Number(valor) : (valor as number);
  return Number.isSafeInteger(numero) && numero > 0 ? numero : undefined;
}

export function validarBusqueda(entrada: Record<string, unknown>): BusquedaDePlanificar {
  const modo = entrada.modo;
  return {
    duplicar: numeroPositivo(entrada.duplicar),
    viaje: numeroPositivo(entrada.viaje),
    modo:
      modo === "agregar-tramo" || modo === "corregir" || modo === "duplicar" || modo === "crear"
        ? modo
        : undefined,
  };
}

export function formularioPedido({
  duplicar,
  viaje,
  modo,
}: BusquedaDePlanificar): FormularioPedido {
  if ((modo === "agregar-tramo" || modo === "corregir") && viaje) return { modo, viajeId: viaje };
  if (duplicar) return { modo: "duplicar", viajeId: duplicar };
  return { modo: "crear", viajeId: undefined };
}

export function claveDelFormulario(entrada: object): string {
  const { modo, viajeId } = formularioPedido(validarBusqueda({ ...entrada }));
  return `${modo}:${viajeId ?? "nuevo"}`;
}
