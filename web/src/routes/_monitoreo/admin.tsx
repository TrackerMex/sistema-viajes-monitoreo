// migracion-administracion, R19 y R21: layout de Administración. Solo el rol
// admin monta las pestañas y sus consultas; cualquier otro rol ve el aviso
// sin permiso y el camino de vuelta al inicio de su rol. Si una consulta
// responde 403 tras perder el rol, useDenegacionAdmin retira la caché
// ["admin", …] y este layout muestra el mismo aviso.
import { Outlet, createFileRoute, useLocation } from "@tanstack/react-router";

import { useDenegacionAdmin } from "../../lib/api/administracion";
import { useFase } from "../../lib/api/fase";
import { Aviso } from "../../lib/ui/Aviso";
import { EncabezadoPagina } from "../../lib/ui/EncabezadoPagina";
import { EnlaceBoton } from "../../lib/ui/EnlaceBoton";
import { SinPermisoAdministracion } from "../../lib/ui/admin/Permiso";

export const Route = createFileRoute("/_monitoreo/admin")({
  component: Administracion,
});

const PESTANAS = [
  { texto: "Resumen", a: "/admin" },
  { texto: "Usuarios", a: "/admin/usuarios" },
  { texto: "Clientes", a: "/admin/clientes" },
  { texto: "Reglas", a: "/admin/reglas" },
] as const;

function Administracion() {
  const {
    sesion,
    auth: { api },
  } = Route.useRouteContext();
  const denegado = useDenegacionAdmin();
  const fase = useFase(api);
  const ruta = useLocation({ select: (ubicacion) => ubicacion.pathname });

  if (sesion.rol !== "admin" || denegado) {
    return <SinPermisoAdministracion rol={sesion.rol} />;
  }

  return (
    <div className="flex min-w-0 flex-col gap-6">
      <EncabezadoPagina
        titulo="Administración"
        miga="Administración"
        descripcion="Resumen, usuarios y clientes."
      />

      <nav aria-label="Secciones de administración" className="flex flex-wrap gap-3">
        {PESTANAS.map((pestana) => {
          const activa =
            pestana.a === "/admin"
              ? ruta === "/admin" || ruta === "/admin/"
              : ruta.startsWith(pestana.a);
          return (
            <EnlaceBoton
              key={pestana.a}
              to={pestana.a}
              variante={activa ? "principal" : "borde"}
              {...(activa ? { "aria-current": "page" as const } : {})}
            >
              {pestana.texto}
            </EnlaceBoton>
          );
        })}
      </nav>

      {fase.soloLectura && fase.estado !== "cargando" ? (
        <Aviso tono="info">Administración está en modo de solo lectura</Aviso>
      ) : null}

      <Outlet />
    </div>
  );
}
