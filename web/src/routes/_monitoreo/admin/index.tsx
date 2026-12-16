// migracion-administracion, R4, R20 y R22: ruta delgada del resumen. La
// consulta reserva su espacio con «Cargando administración…» y la región
// ocupada; un fallo ofrece «Reintentar» junto a la sección.
import { useQuery } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";

import type { ResumenAdmin } from "../../../lib/api/administracion";
import type { ClienteApi } from "../../../lib/auth/api";
import { ErrorDeConsulta } from "../../../lib/ui/ErrorDeConsulta";
import { Esqueleto } from "../../../lib/ui/Esqueleto";
import { Resumen } from "../../../lib/ui/admin/Resumen";

export const Route = createFileRoute("/_monitoreo/admin/")({
  component: ResumenAdminRuta,
});

function ResumenAdminRuta() {
  const {
    auth: { api },
  } = Route.useRouteContext();
  return <VistaResumenAdmin api={api} />;
}

export function VistaResumenAdmin({ api }: { api: ClienteApi }) {
  const consulta = useQuery({
    queryKey: ["admin", "resumen"],
    retry: false,
    queryFn: async ({ signal }) => {
      const datos = await api<ResumenAdmin>("/api/v2/admin/resumen", { signal });
      if (!datos) throw new Error("Respuesta de resumen incompleta.");
      return datos;
    },
  });

  if (consulta.isPending) {
    return (
      <section
        aria-busy="true"
        aria-label="Resumen de administración"
        className="flex min-w-0 flex-col gap-4"
      >
        <p className="text-cuerpo text-texto-2">Cargando administración…</p>
        <Esqueleto etiqueta="Cargando administración" className="min-h-48" />
        <Esqueleto etiqueta="Cargando recientes" className="min-h-32" />
      </section>
    );
  }

  if (consulta.isError && !consulta.data) {
    return (
      <ErrorDeConsulta
        error={consulta.error}
        mensaje="No se pudo cargar el resumen."
        reintentar={() => void consulta.refetch()}
      />
    );
  }

  // Con datos, un error de recarga no desmonta el resumen: el fallo va
  // aparte con su «Reintentar» y lo que ya se ve se conserva (R22).
  return (
    <div className="flex min-w-0 flex-col gap-4">
      {consulta.isError ? (
        <ErrorDeConsulta
          error={consulta.error}
          mensaje="No se pudo cargar el resumen."
          reintentar={() => void consulta.refetch()}
        />
      ) : null}
      <Resumen datos={consulta.data} />
    </div>
  );
}
