// Marco de los layouts con sesión (migracion-auth-roles, R34; sistema-de-diseno,
// R33): MarcoApp con los destinos del grupo y el menú de la cuenta, con el
// nombre del usuario, «Mi cuenta» (la cuenta de Clerk: contraseña y doble
// factor) y «Cerrar sesión».
import { useContext, type ReactNode } from "react";

import { DESTINOS_DE_CLIENTE, DESTINOS_DE_MONITOREO } from "../navegacion";
import { MarcoApp } from "../ui/MarcoApp";
import { CargandoSesion } from "./pantallas";
import { SesionActiva, type EstadoDeAuth } from "./estado";
import type { Grupo } from "./guardas";

const DESTINOS = { monitoreo: DESTINOS_DE_MONITOREO, cliente: DESTINOS_DE_CLIENTE };

export function MarcoDeUsuario({
  grupo,
  nombre,
  auth,
  children,
}: {
  grupo: Grupo;
  nombre: string;
  auth: EstadoDeAuth;
  children: ReactNode;
}) {
  if (useContext(SesionActiva) !== auth.idSesion) return <CargandoSesion />;
  return (
    <MarcoApp
      usuario={{ nombre }}
      destinos={DESTINOS[grupo]}
      alAbrirMiCuenta={() => auth.abrirMiCuenta()}
      alCerrarSesion={() => void auth.cerrarSesion()}
    >
      {children}
    </MarcoApp>
  );
}
