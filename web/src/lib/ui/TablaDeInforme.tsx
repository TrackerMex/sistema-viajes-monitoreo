// Tabla propia de la 16 (importar e informes, R30/R37) sobre las primitivas
// de shadcn/table: rejilla con encabezados reales, desplazamiento dentro de
// su contenedor en pantallas angostas y texto partido sin truncar.
import type { ReactNode } from "react";

import { cn } from "../utils";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "./shadcn/table";
import { Tarjeta } from "./Tarjeta";

export interface ColumnaDeInforme {
  id: string;
  etiqueta: string;
  /** Alineación del encabezado y las celdas (`text-right` para cifras y horas). */
  derecha?: boolean | undefined;
  /**
   * Ancho mínimo con nombre para datos cortos que suelen caber en una
   * línea (folio, económico): si crecen, se parten con `wrap-anywhere`
   * dentro de su celda, sin truncar (3g).
   */
  anchoMinimo?: boolean | undefined;
}

export interface PropsDeTablaDeInforme {
  /** Nombre accesible de la tabla. */
  titulo: string;
  columnas: readonly ColumnaDeInforme[];
  filas: readonly (readonly ReactNode[])[];
  /** Texto junto a la tabla cuando no hay filas (sin ícono de éxito). */
  vacio?: string | undefined;
  /**
   * Versión apilada en celular (Mis informes, 3c/H6): bajo `sm` cada fila se
   * lee completa con sus acciones a la vista, sin desplazamiento lateral.
   */
  apiladaEnMovil?: boolean | undefined;
}

export function TablaDeInforme({
  titulo,
  columnas,
  filas,
  vacio,
  apiladaEnMovil = false,
}: PropsDeTablaDeInforme) {
  return (
    <Tarjeta tono="hoja" className="min-w-0 wrap-anywhere">
      {apiladaEnMovil ? (
        <ul
          className="flex min-w-0 flex-col gap-5 sm:hidden"
          aria-label={`${titulo} en una columna`}
        >
          {filas.map((fila, indice) => (
            <li key={indice} className="min-w-0">
              <dl className="flex flex-col gap-2">
                {columnas.map((columna, indiceCelda) => (
                  <div
                    key={columna.id}
                    className="flex min-w-0 items-baseline justify-between gap-3"
                  >
                    <dt className="shrink-0 text-texto-2">{columna.etiqueta}</dt>
                    <dd
                      className={cn(
                        "min-w-0 wrap-anywhere text-right",
                        columna.anchoMinimo && "ancho-minimo-dato",
                      )}
                    >
                      {fila[indiceCelda]}
                    </dd>
                  </div>
                ))}
              </dl>
            </li>
          ))}
        </ul>
      ) : null}
      <div className={cn("min-w-0 overflow-x-auto", apiladaEnMovil && "hidden sm:block")}>
        <Table aria-label={titulo} className="ancho-minimo-tabla [&_td]:min-w-24 [&_th]:min-w-24">
          <TableHeader>
            <TableRow>
              {columnas.map((columna) => (
                <TableHead
                  key={columna.id}
                  scope="col"
                  className={cn(
                    columna.anchoMinimo && "ancho-minimo-dato",
                    columna.derecha && "text-right",
                  )}
                >
                  {columna.etiqueta}
                </TableHead>
              ))}
            </TableRow>
          </TableHeader>
          <TableBody>
            {filas.map((fila, indice) => (
              <TableRow key={indice}>
                {fila.map((celda, indiceCelda) => (
                  <TableCell
                    key={indiceCelda}
                    className={cn(
                      "wrap-anywhere",
                      columnas[indiceCelda]?.anchoMinimo && "ancho-minimo-dato",
                      columnas[indiceCelda]?.derecha && "text-right tabular-nums",
                    )}
                  >
                    {celda}
                  </TableCell>
                ))}
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </div>
      {!filas.length && vacio ? (
        <p className="pt-3 text-cuerpo-chico text-texto-2 wrap-anywhere">{vacio}</p>
      ) : null}
    </Tarjeta>
  );
}
