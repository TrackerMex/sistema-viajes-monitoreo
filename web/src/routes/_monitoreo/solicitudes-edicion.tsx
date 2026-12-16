// Solicitudes de edición (administrador) de tracker
// (migracion-escritura-monitoreo, R26-R28 y R33): ruta delgada sobre
// RevisarSolicitudes. Solo `admin` ve la bandeja: para cualquier otro rol
// no se consulta nada y se muestra el aviso sin permiso (R39). La lista se
// pide con el GET tipado del contrato; las mutaciones delegan en
// `useOperacion` (fase, errores, confirmación, reintento y recarga).
import { useQuery } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";

import { useOperacion } from "../../lib/api/operacion";
import type { components } from "../../lib/api/tipos";
import { Aviso } from "../../lib/ui/Aviso";
import { EnlaceBoton } from "../../lib/ui/EnlaceBoton";
import { EncabezadoPagina } from "../../lib/ui/EncabezadoPagina";
import { ErrorDeConsulta } from "../../lib/ui/ErrorDeConsulta";
import { Esqueleto } from "../../lib/ui/Esqueleto";
import {
  RevisarSolicitudes,
  type GrupoSolicitudes,
  type SolicitudEdicion,
} from "../../lib/ui/RevisarSolicitudes";

type FilaBandeja = components["schemas"]["SolicitudEdicion"];

interface BusquedaSolicitudes {
  grupo?: GrupoSolicitudes | undefined;
  estado?: string | undefined;
  cliente?: string | undefined;
  pagina?: number | undefined;
}

const ESTADOS_POR_GRUPO: Record<GrupoSolicitudes, readonly string[]> = {
  pendientes: ["pendiente", "en_revision"],
  atendidas: ["aplicada", "rechazada", "cancelada"],
};

function validarBusqueda(busqueda: Record<string, unknown>): BusquedaSolicitudes {
  const grupo =
    busqueda.grupo === "pendientes" || busqueda.grupo === "atendidas" ? busqueda.grupo : undefined;
  // El estado solo vale dentro de su grupo (R26): el incompatible se descarta.
  const estado =
    typeof busqueda.estado === "string" &&
    ESTADOS_POR_GRUPO[grupo ?? "pendientes"].includes(busqueda.estado)
      ? busqueda.estado
      : undefined;
  // `cliente` viaja como id entero en el contrato.
  const cliente =
    typeof busqueda.cliente === "string" && /^\d+$/.test(busqueda.cliente)
      ? String(Number(busqueda.cliente))
      : undefined;
  const pagina =
    typeof busqueda.pagina === "number" &&
    Number.isSafeInteger(busqueda.pagina) &&
    busqueda.pagina > 0
      ? busqueda.pagina
      : undefined;
  return { grupo, estado, cliente, pagina };
}

function comoRegistro(valor: unknown): Record<string, unknown> {
  return typeof valor === "object" && valor !== null && !Array.isArray(valor)
    ? (valor as Record<string, unknown>)
    : {};
}

/** Una fila tipada del contrato a la fila que dibuja la bandeja. */
function aSolicitud(fila: FilaBandeja): SolicitudEdicion {
  const revision = (
    fila["valores_vigentes"] !== undefined || fila["despacho_id"] !== undefined ? fila : null
  ) as components["schemas"]["RevisionSolicitud"] | null;
  const vigentes = revision?.valores_vigentes;
  return {
    id: fila.id,
    estado: fila.estado,
    folio: fila.folio ?? null,
    tramo_numero: fila.tramo_numero ?? null,
    cliente: fila.cliente,
    unidad: fila.unidad ?? null,
    motivo: fila.motivo,
    campos_solicitados: comoRegistro(fila.campos_solicitados),
    valores_actuales: comoRegistro(fila.valores_actuales),
    valores_aplicados:
      fila.valores_aplicados === null || fila.valores_aplicados === undefined
        ? null
        : comoRegistro(fila.valores_aplicados),
    comentario_admin: fila.comentario_admin ?? null,
    created_at: fila.created_at,
    reviewed_at: fila.reviewed_at ?? null,
    applied_at: fila.applied_at ?? null,
    despacho_id: revision?.despacho_id ?? null,
    cliente_id: revision?.cliente_id ?? null,
    solicitado_por: revision?.solicitado_por ?? null,
    revisado_por: revision?.revisado_por ?? null,
    valores_vigentes:
      typeof vigentes === "object" && vigentes !== null && !Array.isArray(vigentes)
        ? (vigentes as Record<string, unknown>)
        : null,
    tiene_conflicto: revision?.tiene_conflicto ?? false,
    version: revision?.version,
  };
}

export const Route = createFileRoute("/_monitoreo/solicitudes-edicion")({
  component: SolicitudesEdicion,
  validateSearch: validarBusqueda,
});

function SolicitudesEdicion() {
  const {
    sesion,
    auth: { api },
  } = Route.useRouteContext();
  const busqueda = Route.useSearch();
  const navegar = Route.useNavigate();
  const { enviar, guardando, aviso, deshabilitado } = useOperacion(api);

  const esAdmin = sesion.rol === "admin";
  const grupo = busqueda.grupo ?? "pendientes";
  const estado = busqueda.estado ?? "";
  const cliente = busqueda.cliente ?? "";
  const pagina = busqueda.pagina ?? 1;
  const clienteId = cliente ? Number(cliente) : undefined;

  const consulta = useQuery({
    queryKey: ["solicitudes-edicion", grupo, estado, cliente, pagina],
    enabled: esAdmin,
    retry: false,
    queryFn: async ({ signal }) => {
      const { data } = await api.GET("/api/v2/solicitudes-edicion", {
        params: {
          query: {
            ...(clienteId !== undefined ? { cliente: clienteId } : {}),
            grupo,
            ...(estado ? { estado } : {}),
            pagina,
            limite: 50,
          },
        },
        signal,
      });
      if (!data) throw new Error("Respuesta de solicitudes incompleta.");
      return data;
    },
  });

  if (!esAdmin) {
    return (
      <div className="flex min-w-0 flex-col gap-6">
        <EncabezadoPagina titulo="Solicitudes de edición" miga="OPERACIÓN / SOLICITUDES" />
        <Aviso
          tono="error"
          acciones={
            <EnlaceBoton to="/inicio" variante="borde">
              Volver a Inicio
            </EnlaceBoton>
          }
        >
          No tienes permiso para esta acción.
        </Aviso>
      </div>
    );
  }

  return (
    <div className="flex min-w-0 flex-col gap-6">
      <EncabezadoPagina titulo="Solicitudes de edición" miga="OPERACIÓN / SOLICITUDES" />
      {consulta.isPending ? (
        <div aria-busy="true">
          <Esqueleto etiqueta="Cargando solicitudes" className="min-h-48" />
        </div>
      ) : consulta.isError ? (
        <ErrorDeConsulta
          error={consulta.error}
          mensaje="No se pudo cargar la lista."
          reintentar={() => void consulta.refetch()}
        />
      ) : (
        <RevisarSolicitudes
          datos={{
            solicitudes: consulta.data.solicitudes.map(aSolicitud),
            pagina: consulta.data.pagina,
            limite: consulta.data.limite,
            total: consulta.data.total,
            resumen: consulta.data.resumen ?? undefined,
          }}
          grupo={grupo}
          estado={estado}
          cliente={cliente}
          aviso={aviso}
          deshabilitado={deshabilitado}
          guardando={guardando}
          alCambiarGrupo={(siguiente) =>
            void navegar({
              search: (previa) => ({
                ...previa,
                grupo: siguiente,
                estado: undefined,
                pagina: undefined,
              }),
            })
          }
          alCambiarEstado={(siguiente) =>
            void navegar({
              search: (previa) => ({
                ...previa,
                estado: siguiente || undefined,
                pagina: undefined,
              }),
            })
          }
          alCambiarCliente={(siguiente) =>
            void navegar({
              search: (previa) => ({
                ...previa,
                cliente: siguiente || undefined,
                pagina: undefined,
              }),
            })
          }
          alPaginar={(siguiente) =>
            void navegar({ search: (previa) => ({ ...previa, pagina: siguiente }) })
          }
          alVolver={() => void navegar({ to: "/inicio" })}
          alRevisar={(solicitud, destino, comentario) => {
            const cuerpo: Record<string, unknown> = { estado: destino };
            if (comentario) cuerpo.comentario = comentario;
            return enviar(
              "PUT",
              `/api/v2/solicitudes-edicion/${solicitud.id}/estado`,
              solicitud.version ?? "",
              cuerpo,
              destino === "rechazada"
                ? "Solicitud rechazada. Quedó registrada en la bitácora del viaje."
                : "Solicitud en revisión. Quedó registrada en la bitácora del viaje.",
            );
          }}
          alAplicar={(solicitud, comentario) => {
            const cuerpo: Record<string, unknown> = {};
            if (comentario) cuerpo.comentario = comentario;
            return enviar(
              "POST",
              `/api/v2/solicitudes-edicion/${solicitud.id}/aplicaciones`,
              solicitud.version ?? "",
              cuerpo,
              "Solicitud aplicada. Los cambios quedaron en el despacho y el tramo.",
            );
          }}
        />
      )}
    </div>
  );
}
