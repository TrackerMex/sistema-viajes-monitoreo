// Los destinos del marco de la muestra (sistema-de-diseno, R35).
import {
  BookOpen,
  ChartColumn,
  LayoutGrid,
  MapPinned,
  OctagonAlert,
  Package,
  Send,
} from "lucide-react";

import type { Destino } from "../lib/ui/MarcoApp";

/** Siete destinos de monitoreo (visual-direction §4) en dos grupos. */
export const DESTINOS_DE_MUESTRA: Destino[][] = [
  [
    { nombre: "Inicio", a: "/inicio", icono: LayoutGrid },
    { nombre: "Viajes", a: "/viajes", icono: Package },
    { nombre: "Despacho", a: "/despacho", icono: Send },
    { nombre: "Seguimiento en vivo", a: "/seguimiento", icono: MapPinned },
  ],
  [
    {
      nombre: "Incidencias",
      a: "/incidencias",
      icono: OctagonAlert,
      contador: { valor: 9, texto: "9 sin cerrar" },
    },
    { nombre: "Bitácora", a: "/bitacora", icono: BookOpen },
    { nombre: "KPIs", a: "/kpis", icono: ChartColumn },
  ],
];
