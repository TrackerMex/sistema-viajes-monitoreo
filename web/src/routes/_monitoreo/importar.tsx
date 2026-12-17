// migracion-importar-informes (16, parte 3, R29): ruta delgada de
// «Importar» (solo admin) sobre `ImportarExcel`.
import { createFileRoute } from "@tanstack/react-router";

import { useFase } from "../../lib/api/fase";
import { EncabezadoPagina } from "../../lib/ui/EncabezadoPagina";
import { ImportarExcel } from "../../lib/ui/ImportarExcel";

export const Route = createFileRoute("/_monitoreo/importar")({
  component: Importar,
});

function Importar() {
  const {
    auth: { api },
    sesion,
  } = Route.useRouteContext();
  const fase = useFase(api);
  const soloLectura = fase.soloLectura || fase.estado === "cargando" || fase.estado === "error";
  return (
    <div className="flex min-w-0 flex-col gap-6">
      <EncabezadoPagina
        titulo="Importar"
        miga="Importar e informes"
        volver={{ a: "/inicio", etiqueta: "Volver a Inicio" }}
      />
      <ImportarExcel
        api={api}
        rol={sesion.rol}
        clientes={sesion.clientes}
        soloLectura={soloLectura}
      />
    </div>
  );
}
