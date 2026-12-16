// Marco de los layouts con sesión (migracion-auth-roles, R34): el nombre del
// usuario, «Mi cuenta» (la cuenta de Clerk: contraseña y doble factor) y
// «Cerrar sesión». sistema-de-diseno lo reviste.
import type { ReactNode } from "react";

import type { EstadoDeAuth } from "./estado";

const BOTON = "min-h-11 rounded-pildora border px-4";

export function MarcoDeUsuario({
  nombre,
  auth,
  children,
}: {
  nombre: string;
  auth: EstadoDeAuth;
  children: ReactNode;
}) {
  return (
    <div className="min-h-dvh">
      <header className="flex flex-wrap items-center justify-end gap-2 border-b p-2">
        <span className="mr-auto px-2">{nombre}</span>
        <button type="button" className={BOTON} onClick={() => auth.abrirMiCuenta()}>
          Mi cuenta
        </button>
        <button type="button" className={BOTON} onClick={() => void auth.cerrarSesion()}>
          Cerrar sesión
        </button>
      </header>
      {children}
    </div>
  );
}
