// Guardas de los layouts (migracion-auth-roles, R29): cada grupo de rutas
// solo para sus roles. Con el rol del otro grupo, el `beforeLoad` del layout
// falla con `SinPermiso`: las rutas hijas no se cargan ni piden sus datos, y
// el layout muestra el aviso.
import type { QueryClient } from "@tanstack/react-query";
import { useRouter, type ErrorComponentProps } from "@tanstack/react-router";

import { Aviso } from "../ui/Aviso";
import { EnlaceBoton } from "../ui/EnlaceBoton";
import { PantallaDePaso } from "../ui/PantallaDePaso";

import type { EstadoDeAuth } from "./estado";
import { FallaDeSesion } from "./pantallas";
import { cargarSesion, esDeMonitoreo, type Sesion } from "./sesion";

export type Grupo = "monitoreo" | "cliente";

export class SinPermiso extends Error {
  /** El grupo de la ruta pedida. */
  readonly grupo: Grupo;

  constructor(grupo: Grupo) {
    super(`Ruta solo para ${grupo}`);
    this.name = "SinPermiso";
    this.grupo = grupo;
  }
}

export async function exigirGrupo(
  context: { queryClient: QueryClient; auth: EstadoDeAuth },
  grupo: Grupo,
): Promise<{ sesion: Sesion }> {
  const sesion = await cargarSesion(context);
  if (esDeMonitoreo(sesion.rol) !== (grupo === "monitoreo")) {
    throw new SinPermiso(grupo);
  }
  return { sesion };
}

export function AvisoDeGrupo({ grupo }: { grupo: Grupo }) {
  const enlace =
    grupo === "monitoreo" ? (
      <EnlaceBoton to="/mis-viajes">Ir a Mis viajes</EnlaceBoton>
    ) : (
      <EnlaceBoton to="/inicio">Ir a Inicio</EnlaceBoton>
    );
  return (
    <PantallaDePaso>
      <Aviso tono="info" titulo="Sin permiso" acciones={enlace}>
        {grupo === "monitoreo"
          ? "Esta sección es solo para el centro de monitoreo."
          : "Esta sección es solo para clientes."}
      </Aviso>
    </PantallaDePaso>
  );
}

/**
 * Error de una ruta con sesión: el aviso del otro grupo (R29) o, si la sesión
 * no se pudo cargar (red, 5xx), el aviso con «Reintentar» (R33).
 */
export function ErrorDeRuta({ error }: ErrorComponentProps) {
  const router = useRouter();
  if (error instanceof SinPermiso) return <AvisoDeGrupo grupo={error.grupo} />;
  return <FallaDeSesion alReintentar={() => void router.invalidate()} />;
}
