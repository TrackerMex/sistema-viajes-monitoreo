// Los destinos del marco por grupo (sistema-de-diseno, R33). Cada feature que
// agrega una pantalla agrega aquí su destino, en el grupo que le toca
// (docs/visual-direction.md §4).
import { LayoutGrid, Package, Send } from "lucide-react";

import type { Destino } from "./ui/MarcoApp";

/** Centro de monitoreo (admin y monitorista). */
export const DESTINOS_DE_MONITOREO: Destino[][] = [
  [
    { nombre: "Inicio", a: "/inicio", icono: LayoutGrid },
    { nombre: "Viajes", a: "/viajes", icono: Package },
    { nombre: "Despacho", a: "/despacho", icono: Send },
  ],
];

/** Clientes (cliente_editor y cliente_lector). */
export const DESTINOS_DE_CLIENTE: Destino[][] = [
  [{ nombre: "Mis viajes", a: "/mis-viajes", icono: LayoutGrid }],
];
