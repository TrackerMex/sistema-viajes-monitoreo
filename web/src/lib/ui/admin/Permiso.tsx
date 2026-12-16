// migracion-administracion, R19: aviso de la guarda de Administración para
// cualquier rol que no sea admin, con el camino de vuelta al inicio de su rol.
import { inicioDe, type Rol } from "../../auth/sesion";
import { Aviso } from "../Aviso";
import { EncabezadoPagina } from "../EncabezadoPagina";
import { EnlaceBoton } from "../EnlaceBoton";

export function SinPermisoAdministracion({ rol }: { rol: Rol }) {
  const destino = inicioDe(rol);
  return (
    <div className="flex min-w-0 flex-col gap-6">
      <EncabezadoPagina titulo="Administración" miga="Administración" />
      <Aviso
        tono="error"
        acciones={
          <EnlaceBoton to={destino} variante="borde">
            {destino === "/inicio" ? "Volver a Inicio" : "Volver a Mis viajes"}
          </EnlaceBoton>
        }
      >
        Tu rol no tiene permiso para esta sección
      </Aviso>
    </div>
  );
}
