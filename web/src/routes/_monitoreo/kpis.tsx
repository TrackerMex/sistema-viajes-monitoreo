// migracion-importar-informes (16, parte 3, R30): ruta delgada de «KPIs»
// sobre `InformesPeriodo` en modo kpis.
import { createFileRoute } from "@tanstack/react-router";

import { useFase } from "../../lib/api/fase";
import { EncabezadoPagina } from "../../lib/ui/EncabezadoPagina";
import { InformesPeriodo } from "../../lib/ui/InformesPeriodo";

export const Route = createFileRoute("/_monitoreo/kpis")({
  component: Kpis,
});

function Kpis() {
  const {
    auth: { api },
    sesion,
  } = Route.useRouteContext();
  const fase = useFase(api);
  const soloLectura = fase.soloLectura || fase.estado === "cargando" || fase.estado === "error";
  return (
    <div className="flex min-w-0 flex-col gap-6">
      <EncabezadoPagina
        titulo="KPIs"
        miga="Importar e informes"
        volver={{ a: "/inicio", etiqueta: "Volver a Inicio" }}
      />
      <InformesPeriodo
        api={api}
        rol={sesion.rol}
        clientes={sesion.clientes}
        soloLectura={soloLectura}
        modo="kpis"
      />
    </div>
  );
}
