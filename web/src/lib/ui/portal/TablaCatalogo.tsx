// migracion-portal-cliente (15, parte D): tabla de catálogo del portal sobre
// la tabla de shadcn, con el mismo aspecto que `Tabla` de pantalla-despacho
// (encabezado en `tarjeta`, texto que se parte sin truncarse y desplazamiento
// horizontal dentro de la tabla en pantallas angostas).
import type { ReactNode } from "react";

import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "../shadcn/table";

export interface PropsDeTablaCatalogo {
  /** Nombre accesible de la tabla (p. ej. «Unidades del cliente»). */
  etiqueta: string;
  encabezados: ReactNode[];
  filas: ReactNode[][];
}

export function TablaCatalogo({ etiqueta, encabezados, filas }: PropsDeTablaCatalogo) {
  return (
    <div className="w-full min-w-0 overflow-x-auto rounded-tarjeta border border-borde bg-fondo">
      <Table aria-label={etiqueta} className="min-w-160">
        <TableHeader>
          <TableRow className="hover:bg-tarjeta">
            {encabezados.map((encabezado, indice) => (
              <TableHead key={indice} scope="col">
                {encabezado}
              </TableHead>
            ))}
          </TableRow>
        </TableHeader>
        <TableBody>
          {filas.map((fila, indiceFila) => (
            <TableRow key={indiceFila}>
              {fila.map((celda, indiceCelda) => (
                <TableCell key={indiceCelda} className="min-w-28 whitespace-normal wrap-anywhere">
                  {celda}
                </TableCell>
              ))}
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </div>
  );
}
