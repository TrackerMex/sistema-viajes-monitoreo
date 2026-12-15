import { createFileRoute, redirect } from "@tanstack/react-router";

import { ErrorDeRuta } from "../lib/auth/guardas";
import { cargarSesion, inicioDe } from "../lib/auth/sesion";

// / no tiene pantalla: lleva a la primera de cada rol, según la API (R28).
export const Route = createFileRoute("/")({
  beforeLoad: async ({ context }) => {
    const sesion = await cargarSesion(context);
    throw redirect({ to: inicioDe(sesion.rol), replace: true });
  },
  errorComponent: ErrorDeRuta,
});
