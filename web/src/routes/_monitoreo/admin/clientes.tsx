// migracion-administracion, R2, R20, R21 y R22: ruta delgada de Clientes.
// La consulta reserva su espacio con «Cargando administración…»; las
// escrituras delegan en useOperacionAdmin (fase, Idempotency-Key e
// If-Match, 412/409, reintento y confirmación).
import { useQuery } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";

import {
  useOperacionAdmin,
  type AltaClienteUsuarioEntrada,
  type ClienteAdmin,
  type ListaClientesAdmin,
} from "../../../lib/api/administracion";
import { useFase } from "../../../lib/api/fase";
import type { ClienteApi } from "../../../lib/auth/api";
import { ErrorDeConsulta } from "../../../lib/ui/ErrorDeConsulta";
import { Esqueleto } from "../../../lib/ui/Esqueleto";
import { Clientes } from "../../../lib/ui/admin/Clientes";

export const Route = createFileRoute("/_monitoreo/admin/clientes")({
  component: ClientesRuta,
});

function ClientesRuta() {
  const {
    auth: { api },
  } = Route.useRouteContext();
  return <VistaClientesAdmin api={api} />;
}

export function VistaClientesAdmin({ api }: { api: ClienteApi }) {
  const fase = useFase(api);
  const operacion = useOperacionAdmin(api);

  const consulta = useQuery({
    queryKey: ["admin", "clientes"],
    retry: false,
    queryFn: async ({ signal }) => {
      const datos = await api<ListaClientesAdmin>("/api/v2/admin/clientes", { signal });
      if (!datos) throw new Error("Respuesta de clientes incompleta.");
      return datos;
    },
  });

  if (consulta.isPending) {
    return (
      <section aria-busy="true" aria-label="Clientes" className="flex min-w-0 flex-col gap-4">
        <p className="text-cuerpo text-texto-2">Cargando administración…</p>
        <Esqueleto etiqueta="Cargando administración" className="min-h-48" />
        <Esqueleto etiqueta="Cargando clientes" className="min-h-32" />
      </section>
    );
  }

  if (consulta.isError && !consulta.data) {
    return (
      <ErrorDeConsulta
        error={consulta.error}
        mensaje="No se pudo cargar el catálogo de clientes."
        reintentar={() => void consulta.refetch()}
      />
    );
  }

  const soloLectura = fase.soloLectura || consulta.data.escritura_nativa === false;

  // Con datos, un error de recarga no desmonta el catálogo ni el diálogo
  // abierto con su captura: el fallo va aparte con su «Reintentar» (R22).
  return (
    <div className="flex min-w-0 flex-col gap-4">
      {consulta.isError ? (
        <ErrorDeConsulta
          error={consulta.error}
          mensaje="No se pudo cargar el catálogo de clientes."
          reintentar={() => void consulta.refetch()}
        />
      ) : null}
      <Clientes
        clientes={consulta.data.clientes}
        soloLectura={soloLectura}
        aviso={operacion.aviso}
        guardando={operacion.guardando}
        deshabilitado={operacion.deshabilitado}
        alCrearCliente={(nombre) =>
          operacion.crear(
            "/api/v2/admin/clientes",
            { nombre },
            `Cliente «${nombre}» guardado. Consulta el cambio en Clientes.`,
          )
        }
        alRenombrarCliente={(cliente: ClienteAdmin, nombre: string) =>
          operacion.editar(
            `/api/v2/admin/clientes/${cliente.id}`,
            cliente.version,
            { nombre },
            `Cliente «${nombre}» guardado. Consulta el cambio en Clientes.`,
          )
        }
        alCambiarEstadoCliente={(cliente: ClienteAdmin, activo: boolean) =>
          operacion.editar(
            `/api/v2/admin/clientes/${cliente.id}`,
            cliente.version,
            { activo },
            activo
              ? `Cliente «${cliente.nombre}» reactivado. Consulta el cambio en Clientes.`
              : `Cliente «${cliente.nombre}» desactivado. Consulta el cambio en Clientes.`,
          )
        }
        alCrearClienteUsuario={(entrada: AltaClienteUsuarioEntrada) =>
          operacion.crear(
            "/api/v2/admin/cliente-usuario",
            entrada,
            "Cliente y usuario guardados. Consulta el cambio en Clientes; el usuario quedó en Usuarios y su acceso está pendiente de vinculación.",
          )
        }
      />
    </div>
  );
}
