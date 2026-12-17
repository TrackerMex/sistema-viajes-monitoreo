// Los destinos del marco por grupo (sistema-de-diseno, R33). Cada feature que
// agrega una pantalla agrega aquí su destino, en el grupo que le toca
// (docs/visual-direction.md §4).
import {
  BookOpen,
  CircleAlert,
  ClipboardList,
  LayoutGrid,
  MapPinned,
  Package,
  Send,
  ShieldCheck,
  Trash2,
} from "lucide-react";

import type { Destino } from "./ui/MarcoApp";

/** Centro de monitoreo (admin y monitorista). */
export const DESTINOS_DE_MONITOREO: Destino[][] = [
  [
    { nombre: "Inicio", a: "/inicio", icono: LayoutGrid },
    { nombre: "Seguimiento en vivo", a: "/seguimiento", icono: MapPinned },
    { nombre: "Viajes", a: "/viajes", icono: Package },
    { nombre: "Despacho", a: "/despacho", icono: Send },
    { nombre: "Incidencias", a: "/incidencias", icono: CircleAlert },
    { nombre: "Bitácora", a: "/bitacora", icono: BookOpen },
    { nombre: "Papelera", a: "/papelera", icono: Trash2 },
  ],
];

export const DESTINOS_DE_ADMIN: Destino[][] = [
  ...DESTINOS_DE_MONITOREO,
  [
    { nombre: "Solicitudes de edición", a: "/solicitudes-edicion", icono: ClipboardList },
    { nombre: "Administración", a: "/admin", icono: ShieldCheck },
  ],
];

/** Clientes (cliente_editor y cliente_lector). */
export const DESTINOS_DE_CLIENTE: Destino[][] = [
  [
    { nombre: "Mis viajes", a: "/mis-viajes", icono: LayoutGrid },
    { nombre: "Mis solicitudes", a: "/mis-solicitudes", icono: ClipboardList },
  ],
];

/** El contador pertenece a la sesión, nunca se añade a los destinos globales. */
export function destinosDeMonitoreo(
  administrador: boolean,
  activas: number | undefined,
): Destino[][] {
  const grupos = administrador ? DESTINOS_DE_ADMIN : DESTINOS_DE_MONITOREO;
  if (activas === undefined || !Number.isSafeInteger(activas) || activas < 0) return grupos;
  const contador = { valor: activas, texto: activas === 1 ? "1 activa" : `${activas} activas` };
  return grupos.map((grupo) =>
    grupo.map((destino) => (destino.a === "/incidencias" ? { ...destino, contador } : destino)),
  );
}
