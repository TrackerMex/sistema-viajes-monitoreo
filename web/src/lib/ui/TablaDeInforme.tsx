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
   * línea (folio, económico): si crecen, se parten con `wrap-break-word`
   * dentro de su celda, sin truncar (3g/3i).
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
  /**
   * Tarjetas bajo `md` (768 px, detalle del informe, encargo 3h): las dos
   * primeras celdas van de título (folio y económico) y el resto con su
   * etiqueta; desde `md` se lee la tabla, que se desplaza en su marco.
   */
  tarjetas?: boolean | undefined;
}

export function TablaDeInforme({
  titulo,
  columnas,
  filas,
  vacio,
  apiladaEnMovil = false,
  tarjetas = false,
}: PropsDeTablaDeInforme) {
  return (
    <Tarjeta tono="hoja" className="min-w-0">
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
                        "min-w-0 text-right",
                        columna.anchoMinimo ? "wrap-break-word" : "wrap-anywhere",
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
        <Table
          aria-label={titulo}
          className={cn(
            tarjetas ? "md:ancho-minimo-tabla" : "ancho-minimo-tabla",
            // `min-w-28` (no 24): con 96 px el folio normal `TN-48340`
            // no cabe y se parte por el guion a 1440 (3i, R37).
            "[&_td]:min-w-28 [&_th]:min-w-28",
            tarjetas && "max-md:block max-md:[&_td]:min-w-0 max-md:[&_th]:min-w-0",
          )}
        >
          <TableHeader className={tarjetas ? "max-md:hidden" : undefined}>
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
          <TableBody className={tarjetas ? "max-md:block max-md:space-y-3" : undefined}>
            {filas.map((fila, indice) => (
              <TableRow
                key={indice}
                className={
                  tarjetas
                    ? "max-md:flex max-md:flex-wrap max-md:items-baseline max-md:gap-x-2 max-md:rounded-tarjeta max-md:border max-md:border-borde max-md:p-3"
                    : undefined
                }
              >
                {fila.map((celda, indiceCelda) => (
                  <TableCell
                    key={indiceCelda}
                    data-etiqueta={
                      tarjetas && indiceCelda >= 2 ? columnas[indiceCelda]?.etiqueta : undefined
                    }
                    className={cn(
                      // El folio normal no se parte a 1440 (su min-content es
                      // el folio entero); uno largo sí se parte dentro de su
                      // celda al no caber (R37), sin truncarse.
                      columnas[indiceCelda]?.anchoMinimo ? "wrap-break-word" : "wrap-anywhere",
                      columnas[indiceCelda]?.anchoMinimo && "ancho-minimo-dato",
                      columnas[indiceCelda]?.derecha && "text-right tabular-nums",
                      tarjetas &&
                        indiceCelda === 0 &&
                        "max-md:text-titulo-tarjeta max-md:font-medium",
                      tarjetas && indiceCelda === 1 && "max-md:text-texto-2",
                      tarjetas &&
                        indiceCelda >= 2 &&
                        "celda-con-etiqueta max-md:flex max-md:basis-full max-md:items-baseline max-md:justify-between max-md:gap-3",
                    )}
                  >
                    {tarjetas && indiceCelda >= 2 ? (
                      <span className="min-w-0 text-right">{celda}</span>
                    ) : (
                      celda
                    )}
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
