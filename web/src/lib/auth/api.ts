// La interfaz de migracion-auth-roles (R27) comparte el cliente tipado y
// el estado de la sesión con las llamadas a api.GET(...) (R28 de lectura).
import { crearCliente, type OpcionesDelCliente } from "../api/cliente";

export { ErrorDeApi, type OpcionesDelCliente } from "../api/cliente";
export type RutaDeApi = `/api/v2/${string}`;
export type ClienteApi = ReturnType<typeof crearClienteApi>;

export function crearClienteApi(opciones: OpcionesDelCliente) {
  const cliente = crearCliente(opciones);
  // El contrato anterior acepta una URL ya construida y un cuerpo ya serializado.
  // Solo este adaptador desconoce los parámetros del esquema de cada ruta.
  const solicitar = cliente.request as (
    metodo: string,
    ruta: RutaDeApi,
    init: RequestInit & { bodySerializer: (body: BodyInit) => BodyInit },
  ) => Promise<{ data: unknown }>;

  async function pedir<T>(ruta: RutaDeApi, init: RequestInit = {}): Promise<T> {
    const { data } = await solicitar(init.method ?? "GET", ruta, {
      ...init,
      bodySerializer: (body) => body,
    });
    return data as T;
  }

  return Object.assign(pedir, cliente);
}
