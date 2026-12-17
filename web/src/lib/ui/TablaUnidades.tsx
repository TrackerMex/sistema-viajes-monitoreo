// Tabla propia de unidades para el modo Lista de Seguimiento en vivo (R11).
// Construida sobre las primitivas de `shadcn/table` sin modificar `Tabla.tsx`.
import type { UnidadSeguimientoVivo } from "../api/mapa";
import { formatearFechaHora } from "../dominio/fechas";
import { Boton } from "./Boton";
import { ChipEstado } from "./ChipEstado";
import { ICONO_ESTADO_MAPA, type EstadoTonoMapa } from "./MapaTracker";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "./shadcn/table";
import { Tarjeta } from "./Tarjeta";

export interface FilaUnidadTabla {
  unidad: UnidadSeguimientoVivo;
  estadoTexto: string;
  tono: "ok" | "riesgo" | "retraso" | "neutro";
  iconoTono: EstadoTonoMapa;
  ultimoGpsTexto: string;
}

export interface PropsDeTablaUnidades {
  filas: readonly FilaUnidadTabla[];
  alSeleccionar: (unidad: UnidadSeguimientoVivo) => void;
}

export function TablaUnidades({ filas, alSeleccionar }: PropsDeTablaUnidades) {
  return (
    <Tarjeta tono="hoja" className="min-w-0">
      <div className="min-w-0 overflow-x-auto">
        <Table aria-label="Unidades en seguimiento">
          <TableHeader>
            <TableRow>
              <TableHead scope="col">Unidad</TableHead>
              <TableHead scope="col">Viaje</TableHead>
              <TableHead scope="col">Operador</TableHead>
              <TableHead scope="col">Estado</TableHead>
              <TableHead scope="col">Velocidad</TableHead>
              <TableHead scope="col">Último GPS</TableHead>
              <TableHead scope="col">ETA</TableHead>
              <TableHead scope="col">Acción</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {filas.map(({ unidad, estadoTexto, tono, iconoTono, ultimoGpsTexto }) => (
              <TableRow key={unidad.unidad_id}>
                <TableCell className="font-medium text-texto whitespace-nowrap">
                  {unidad.economico}
                </TableCell>
                <TableCell className="text-texto-2 whitespace-nowrap">
                  {unidad.folio ?? "—"}
                </TableCell>
                <TableCell className="text-texto-2 wrap-anywhere">
                  {unidad.operador ?? "—"}
                </TableCell>
                <TableCell>
                  <ChipEstado
                    tono={tono}
                    icono={ICONO_ESTADO_MAPA[iconoTono]}
                    className="shrink-0 whitespace-nowrap"
                  >
                    {estadoTexto}
                  </ChipEstado>
                </TableCell>
                <TableCell className="tabular-nums text-texto-2">
                  {unidad.gps
                    ? unidad.gps.detenido
                      ? `Detenido (${unidad.gps.velocidad} km/h)`
                      : `${unidad.gps.velocidad} km/h`
                    : "—"}
                </TableCell>
                <TableCell className="text-texto-2 wrap-anywhere">{ultimoGpsTexto}</TableCell>
                <TableCell className="tabular-nums text-texto-2">
                  {unidad.eta ? formatearFechaHora(unidad.eta) : "—"}
                </TableCell>
                <TableCell>
                  <Boton variante="borde" onClick={() => alSeleccionar(unidad)}>
                    Ver ficha
                  </Boton>
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </div>
    </Tarjeta>
  );
}
