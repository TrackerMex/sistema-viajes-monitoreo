// motor-reglas (18, R22): ruta delgada de Reglas. La vista vive en
// lib/ui/ReglasAdmin para probar la tabla sin montar todo el layout; la
// guarda de admin y el aviso de solo lectura del layout los pone admin.tsx.
import { createFileRoute } from "@tanstack/react-router";

import { ReglasAdmin } from "../../../lib/ui/ReglasAdmin";

export const Route = createFileRoute("/_monitoreo/admin/reglas")({
  component: ReglasRuta,
});

function ReglasRuta() {
  const {
    auth: { api },
  } = Route.useRouteContext();
  return <ReglasAdmin api={api} />;
}
