// Marco de los layouts con sesión (migracion-auth-roles, R34; sistema-de-diseno,
// R33): MarcoApp con los destinos del grupo y el menú de la cuenta, con el
// nombre del usuario, «Mi cuenta» (la cuenta de Clerk: contraseña y doble
// factor) y «Cerrar sesión».
import { useContext, type ReactNode } from "react";

import { useAhora, useFase, useRevisandoSesion } from "../api/fase";
import { DESTINOS_DE_CLIENTE, DESTINOS_DE_MONITOREO } from "../navegacion";
import { EstadoDatos } from "../ui/EstadoDatos";
import { MarcoApp } from "../ui/MarcoApp";
import { CargandoSesion } from "./pantallas";
import { SesionActiva, type EstadoDeAuth } from "./estado";
import type { Grupo } from "./guardas";

const DESTINOS = { monitoreo: DESTINOS_DE_MONITOREO, cliente: DESTINOS_DE_CLIENTE };

interface PropsDeMarco {
  grupo: Grupo;
  nombre: string;
  auth: EstadoDeAuth;
  children: ReactNode;
}

export function MarcoDeUsuario(props: PropsDeMarco) {
  // Desmontar también la consulta de fase de la cuenta anterior mientras
  // el router vuelve a evaluar los permisos de la sesión activa.
  if (useContext(SesionActiva) !== props.auth.idSesion) return <CargandoSesion />;
  return <MarcoDeSesion {...props} />;
}

function MarcoDeSesion({ grupo, nombre, auth, children }: PropsDeMarco) {
  const fase = useFase(auth.api);
  const ahora = useAhora();
  if (useRevisandoSesion()) return <CargandoSesion />;
  const aviso = fase.escrituraNativa ? undefined : (
    <EstadoDatos
      estado={fase.estado}
      ultimoRefresco={fase.ultimoRefresco}
      ahora={ahora}
      alReintentar={fase.reintentar}
    />
  );

  return (
    <MarcoApp
      usuario={{ nombre }}
      destinos={DESTINOS[grupo]}
      alAbrirMiCuenta={() => auth.abrirMiCuenta()}
      alCerrarSesion={() => void auth.cerrarSesion()}
      aviso={aviso}
    >
      {children}
    </MarcoApp>
  );
}
