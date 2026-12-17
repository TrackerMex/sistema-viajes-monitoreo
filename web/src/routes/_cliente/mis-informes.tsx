// migracion-importar-informes (16, parte 3, R30): ruta delgada de
// «Mis informes» del portal sobre `InformesPeriodo` en modo guardados.
import { createFileRoute } from "@tanstack/react-router";

import { useFase } from "../../lib/api/fase";
import { EncabezadoPagina } from "../../lib/ui/EncabezadoPagina";
import { InformesPeriodo } from "../../lib/ui/InformesPeriodo";

export const Route = createFileRoute("/_cliente/mis-informes")({
  component: MisInformes,
});

function MisInformes() {
  const {
    auth: { api },
    sesion,
  } = Route.useRouteContext();
  const fase = useFase(api);
  const soloLectura = fase.soloLectura || fase.estado === "cargando" || fase.estado === "error";
  return (
    <div className="flex min-w-0 flex-col gap-6">
      <EncabezadoPagina
        titulo="Mis informes"
        miga={
          sesion.clientes.length === 1
            ? (sesion.clientes[0]?.nombre ?? "Portal del cliente")
            : "Portal del cliente"
        }
        volver={{ a: "/mis-viajes", etiqueta: "Volver a Mis viajes" }}
      />
      <InformesPeriodo
        api={api}
        rol={sesion.rol}
        clientes={sesion.clientes}
        soloLectura={soloLectura}
        modo="guardados"
      />
    </div>
  );
}
