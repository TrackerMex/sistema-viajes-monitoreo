// migracion-administracion (14), R3, R7, R9, R11, R12, R20-R24: ruta
// delgada de Usuarios. Lee el catálogo y el de clientes para asignar; las
// escrituras delegan en useOperacionAdmin (fase, Idempotency-Key e If-Match,
// 412/409, reintento y confirmación). La guarda de admin y el aviso de solo
// lectura del layout los pone _monitoreo/admin.tsx.
import { useQuery } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";

import { useOperacionAdmin } from "../../../lib/api/administracion";
import type { components } from "../../../lib/api/tipos";
import { useFase } from "../../../lib/api/fase";
import type { ClienteApi } from "../../../lib/auth/api";
import { Usuarios } from "../../../lib/ui/admin/Usuarios";

type ListaCuentasAdmin = components["schemas"]["ListaCuentasAdmin"];
type ListaClientesAdmin = components["schemas"]["ListaClientesAdmin"];

export const Route = createFileRoute("/_monitoreo/admin/usuarios")({
  component: UsuariosRuta,
});

function UsuariosRuta() {
  const {
    sesion,
    auth: { api },
  } = Route.useRouteContext();
  return <VistaUsuariosAdmin api={api} correoActor={sesion.correo} />;
}

export function VistaUsuariosAdmin({
  api,
  correoActor,
}: {
  api: ClienteApi;
  correoActor?: string;
}) {
  const fase = useFase(api);
  const operacion = useOperacionAdmin(api);

  const consulta = useQuery({
    queryKey: ["admin", "usuarios"],
    retry: false,
    queryFn: async ({ signal }) => {
      const datos = await api<ListaCuentasAdmin>("/api/v2/admin/usuarios", { signal });
      if (!datos) throw new Error("Respuesta de usuarios incompleta.");
      return datos;
    },
  });

  const catalogo = useQuery({
    queryKey: ["admin", "clientes"],
    retry: false,
    queryFn: async ({ signal }) => {
      const datos = await api<ListaClientesAdmin>("/api/v2/admin/clientes", { signal });
      if (!datos) throw new Error("Respuesta de clientes incompleta.");
      return datos;
    },
  });

  const soloLectura =
    fase.soloLectura || (consulta.data ? consulta.data.escritura_nativa === false : false);

  return (
    <Usuarios
      usuarios={consulta.data?.usuarios ?? []}
      clientes={(catalogo.data?.clientes ?? []).map((cliente) => ({
        id: cliente.id,
        nombre: cliente.nombre,
        activo: cliente.activo,
      }))}
      actor={correoActor ? { correo: correoActor } : undefined}
      operaciones={{
        alCrear: (datos) => operacion.crear("/api/v2/admin/usuarios", datos, altaExito),
        alEditar: (cuenta, cambios) =>
          operacion.editar(
            `/api/v2/admin/usuarios/${cuenta.id}`,
            cuenta.version,
            cambios,
            `Usuario «${cambios.nombre ?? cuenta.nombre}» guardado. Consulta el cambio en Usuarios.`,
          ),
        alReemplazarClientes: (cuenta, clienteIds) =>
          operacion.reemplazar(
            `/api/v2/admin/usuarios/${cuenta.id}/clientes`,
            cuenta.version,
            { cliente_ids: clienteIds },
            `Clientes de «${cuenta.nombre}» actualizados. Consulta el cambio en Usuarios.`,
          ),
        alCambiarActivo: (cuenta, activo) =>
          operacion.editar(
            `/api/v2/admin/usuarios/${cuenta.id}`,
            cuenta.version,
            { activo },
            activo
              ? `«${cuenta.nombre}» reactivado. Consulta el cambio en Usuarios.`
              : `«${cuenta.nombre}» desactivado. Consulta el cambio en Usuarios.`,
          ),
      }}
      cargando={consulta.isPending}
      errorDeConsulta={consulta.isError ? "No se pudo cargar el catálogo de usuarios." : null}
      alReintentar={() => void consulta.refetch()}
      clientesCargando={catalogo.isPending}
      errorCatalogoClientes={catalogo.isError ? "No se pudo cargar el catálogo de clientes." : null}
      alReintentarClientes={() => void catalogo.refetch()}
      soloLectura={soloLectura}
      aviso={operacion.aviso}
      guardando={operacion.guardando}
      deshabilitado={operacion.deshabilitado}
    />
  );
}

const altaExito = "Usuario guardado en Usuarios. Su acceso está pendiente de vinculación.";
