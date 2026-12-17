// migracion-portal-cliente (15, parte D, R65–R67): tabla de catálogo del portal
// sobre la tabla de shadcn, con el aspecto de `Tabla` de pantalla-despacho.
// Donde no caben todas las columnas, cada fila es una tarjeta: el primer dato de
// título, los demás con su etiqueta y las acciones abajo. Es la misma tabla, sin
// repetir nada en el DOM: los roles van escritos porque al cambiar `display` hay
// navegadores que dejan de anunciarla como tabla.
/* oxlint-disable jsx-a11y/prefer-tag-over-role -- cada componente ya pinta su etiqueta de tabla */
import type { ReactNode } from "react";

import { cn } from "../../utils";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "../shadcn/table";
import { partible } from "./textos";

export interface FilaDeCatalogo {
  id: number;
  /** En el orden de `encabezados`; el primero es el título de la tarjeta. */
  datos: ReactNode[];
  acciones?: ReactNode;
}

export interface PropsDeTablaCatalogo {
  /** Nombre accesible de la tabla (p. ej. «Unidades del cliente»). */
  etiqueta: string;
  encabezados: string[];
  filas: FilaDeCatalogo[];
  /** Desde qué ancho caben todas las columnas; debajo van tarjetas. */
  tablaDesde?: "lg" | "xl";
}

/** Solo las clases de tarjeta: las de tabla son las mismas en los dos anchos. */
const TARJETAS = {
  lg: {
    bloque: "max-lg:block",
    encabezado: "max-lg:sr-only",
    fila: "max-lg:grid max-lg:gap-x-6 max-lg:gap-y-2 max-lg:p-4 max-lg:hover:bg-fondo md:max-lg:grid-cols-2",
    celda: "max-lg:flex max-lg:min-w-0 max-lg:items-baseline max-lg:gap-3 max-lg:p-0",
    titulo: "max-lg:col-span-full max-lg:text-seccion",
    acciones: "max-lg:col-span-full max-lg:block max-lg:p-0 max-lg:empty:hidden",
    etiqueta: "lg:hidden",
    botones: "max-lg:-ml-5 max-lg:*:text-left",
  },
  xl: {
    bloque: "max-xl:block",
    encabezado: "max-xl:sr-only",
    fila: "max-xl:grid max-xl:gap-x-6 max-xl:gap-y-2 max-xl:p-4 max-xl:hover:bg-fondo md:max-xl:grid-cols-2",
    celda: "max-xl:flex max-xl:min-w-0 max-xl:items-baseline max-xl:gap-3 max-xl:p-0",
    titulo: "max-xl:col-span-full max-xl:text-seccion",
    acciones: "max-xl:col-span-full max-xl:block max-xl:p-0 max-xl:empty:hidden",
    etiqueta: "xl:hidden",
    botones: "max-xl:-ml-5 max-xl:*:text-left",
  },
};

export function TablaCatalogo({
  etiqueta,
  encabezados,
  filas,
  tablaDesde = "lg",
}: PropsDeTablaCatalogo) {
  const tarjeta = TARJETAS[tablaDesde];
  return (
    <div className="w-full min-w-0 overflow-x-auto rounded-tarjeta border border-borde bg-fondo">
      <Table role="table" aria-label={etiqueta} className={tarjeta.bloque}>
        <TableHeader role="rowgroup" className={tarjeta.encabezado}>
          <TableRow role="row" className="hover:bg-tarjeta">
            {encabezados.map((encabezado) => (
              <TableHead key={encabezado} role="columnheader" scope="col">
                {encabezado}
              </TableHead>
            ))}
            <TableHead role="columnheader" scope="col">
              <span className="sr-only">Opciones</span>
            </TableHead>
          </TableRow>
        </TableHeader>
        <TableBody role="rowgroup" className={tarjeta.bloque}>
          {filas.map(({ id, datos, acciones }) => (
            <TableRow key={id} role="row" className={tarjeta.fila}>
              {datos.map((dato, indice) => (
                <TableCell
                  key={encabezados[indice]}
                  role="cell"
                  className={cn("min-w-28", tarjeta.celda, indice === 0 && tarjeta.titulo)}
                >
                  {indice > 0 ? (
                    // El encabezado de la columna ya lo anuncia.
                    <span
                      aria-hidden="true"
                      className={cn("w-28 shrink-0 text-texto-tenue", tarjeta.etiqueta)}
                    >
                      {encabezados[indice]}
                    </span>
                  ) : null}
                  <div className="min-w-0 wrap-break-word">
                    {typeof dato === "string" ? partible(dato) : dato}
                  </div>
                </TableCell>
              ))}
              <TableCell role="cell" className={tarjeta.acciones}>
                {acciones ? (
                  <div className={cn("flex flex-wrap gap-1", tarjeta.botones)}>{acciones}</div>
                ) : null}
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </div>
  );
}
