// Los destinos del marco por grupo (sistema-de-diseno, R33). Cada feature que
// agrega una pantalla agrega aquí su destino, en el grupo que le toca
// (docs/visual-direction.md §4).
import {
  BookOpen,
  CalendarPlus,
  ChartColumn,
  CircleAlert,
  ClipboardList,
  Contact,
  FileSpreadsheet,
  FileText,
  LayoutGrid,
  MapPinned,
  Package,
  Send,
  ShieldCheck,
  Trash2,
  Truck,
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
    { nombre: "KPIs", a: "/kpis", icono: ChartColumn },
    { nombre: "Informes", a: "/informes", icono: FileText },
    { nombre: "Papelera", a: "/papelera", icono: Trash2 },
  ],
];

export const DESTINOS_DE_ADMIN: Destino[][] = [
  ...DESTINOS_DE_MONITOREO,
  [
    { nombre: "Solicitudes de edición", a: "/solicitudes-edicion", icono: ClipboardList },
    { nombre: "Importar", a: "/importar", icono: FileSpreadsheet },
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

/**
 * R50/R65/R67: destinos del portal por rol. Ambos roles ven «Mis viajes»,
 * «Mis solicitudes», «Unidades» y «Contactos» (el lector, en modo consulta);
 * solo el editor ve además «Planificar viaje», en ningún lado el lector.
 */
export function destinosDeCliente(esEditor: boolean): Destino[][] {
  return [
    [
      { nombre: "Mis viajes", a: "/mis-viajes", icono: LayoutGrid },
      ...(esEditor ? [{ nombre: "Planificar viaje", a: "/planificar", icono: CalendarPlus }] : []),
      { nombre: "Mis solicitudes", a: "/mis-solicitudes", icono: ClipboardList },
      { nombre: "Unidades", a: "/unidades", icono: Truck },
      { nombre: "Contactos", a: "/contactos", icono: Contact },
      { nombre: "Mis informes", a: "/mis-informes", icono: FileText },
    ],
  ];
}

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
