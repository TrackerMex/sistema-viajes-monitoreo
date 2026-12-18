// pantalla-despacho, R8, R13–R15: tabla compartida de viajes sobre shadcn/table.
// Solo presenta las filas; sin título, filtros ni paginación.
import { estadoViaje } from "../dominio/estados";
import { fechaDeInicio, hora, textoEta } from "../dominio/fechas";
import { rutaDeTramo, tramoEnCurso, type Viaje } from "../dominio/viajes";
import { Avatar } from "./Avatar";
import { ChipEstado } from "./ChipEstado";
import { EnlaceBoton } from "./EnlaceBoton";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "./shadcn/table";

export interface PropsDeTabla {
  viajes: readonly Viaje[];
  /**
   * ETA por viaje (`viaje_id` → instante RFC 3339 o `null`). La columna ETA
   * está siempre (4b/6): sin este dato o mientras carga se pinta «—».
   */
  etas?: Readonly<Record<number, string | null>> | undefined;
  /** Alertas activas por viaje (motor-reglas, R16); sin resumen, 0. */
  resumen?: Record<string, { activas: number }> | undefined;
}

export function Tabla({ viajes, etas, resumen }: PropsDeTabla) {
  const ahora = new Date();

  return (
    <div className="w-full min-w-0 overflow-hidden rounded-tarjeta border border-borde bg-fondo">
      <Table>
        <TableHeader>
          <TableRow className="hover:bg-tarjeta">
            <TableHead>Folio</TableHead>
            <TableHead>Ruta</TableHead>
            <TableHead>Operador</TableHead>
            <TableHead>Unidad</TableHead>
            <TableHead className="text-right tabular-nums">Cita</TableHead>
            <TableHead>ETA</TableHead>
            <TableHead>Estado</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {viajes.map((viaje) => {
            const tramo = tramoEnCurso(viaje.tramos);
            const estado = estadoViaje(
              viaje,
              tramo,
              ahora,
              undefined,
              30,
              resumen?.[String(viaje.id)]?.activas ?? 0,
            );
            const operador = viaje.operador?.trim() || "Sin asignar";
            const cita =
              viaje.estado === "completado" ? viaje.ultima_descarga : tramo?.descarga_programada;

            return (
              <TableRow key={viaje.id}>
                <TableCell className="min-w-32 whitespace-normal">
                  <div className="flex min-w-0 flex-col items-start gap-1">
                    <EnlaceBoton
                      variante="enlace"
                      className="min-w-11 justify-start px-0"
                      to={"/viajes/" + viaje.id}
                    >
                      {viaje.folio}
                    </EnlaceBoton>
                    <span className="text-etiqueta text-texto-tenue tabular-nums">
                      {fechaDeInicio(viaje.fecha_inicio)}
                    </span>
                  </div>
                </TableCell>
                <TableCell className="min-w-48 whitespace-normal">
                  <div className="flex min-w-0 flex-col gap-1">
                    <span className="font-medium text-texto wrap-anywhere">
                      {rutaDeTramo(tramo)}
                    </span>
                    <span className="text-etiqueta text-texto-tenue wrap-anywhere">
                      {viaje.cliente_nombre}
                    </span>
                  </div>
                </TableCell>
                <TableCell className="min-w-40 whitespace-normal">
                  <div className="flex min-w-0 items-center gap-2">
                    <Avatar nombre={viaje.operador ?? ""} decorativo />
                    <span className="min-w-0 text-texto wrap-anywhere">{operador}</span>
                  </div>
                </TableCell>
                <TableCell className="font-medium text-texto tabular-nums">
                  {viaje.economico}
                </TableCell>
                <TableCell className="text-right text-texto tabular-nums">
                  {cita ? hora(cita) : "—"}
                </TableCell>
                <TableCell className="text-texto tabular-nums">
                  {etas?.[viaje.id] ? textoEta(etas[viaje.id] as string, ahora) : "—"}
                </TableCell>
                <TableCell>
                  <ChipEstado tono={estado.tono} icono={estado.icono}>
                    {estado.texto}
                  </ChipEstado>
                </TableCell>
              </TableRow>
            );
          })}
        </TableBody>
      </Table>
    </div>
  );
}
