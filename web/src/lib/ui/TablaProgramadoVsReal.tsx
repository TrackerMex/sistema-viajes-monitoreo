import { estadoTramo } from "../dominio/estados";
import { formatearFechaHora } from "../dominio/fechas";
import { diferenciaMinutos, rutaDeTramo, tramoEnCurso, type Tramo } from "../dominio/viajes";
import { cn } from "../utils";
import { Aviso } from "./Aviso";
import { ChipEstado } from "./ChipEstado";
import { Segmentado } from "./Segmentado";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "./shadcn/table";
import { Tarjeta } from "./Tarjeta";

export interface PropsDeTablaProgramadoVsReal {
  tramos: Tramo[];
  tramo?: number | undefined;
  alCambiar: (numero: number) => void;
  ocultarMonitorista: boolean;
}

type Dato = string | null | undefined;
type Hito = [nombre: string, lugar: Dato, programado: Dato, real: Dato];

function hitos(t: Tramo) {
  const filas: Hito[] = [
    ["Salida de patio", t.origen, t.salida_patio, t.salida_patio_real],
    ["Llegada a carga", t.lugar_carga, t.cita_carga, t.cita_carga_real],
    ["Salida de carga", t.lugar_carga, t.salida_carga, t.salida_carga_real],
    ["Descarga", t.destino, t.descarga_programada, t.descarga_real],
  ];
  if (t.requiere_regreso_origen) {
    filas.push(["Regreso a origen", t.origen, t.regreso_origen_programado, t.regreso_origen_real]);
  }
  return filas;
}

function HoraConFecha({ valor }: { valor: Dato }) {
  if (!valor) return <span className="text-texto-tenue">—</span>;
  const [fecha, hora] = formatearFechaHora(valor).split(" ");
  return (
    <time dateTime={valor}>
      {hora} <span className="block text-etiqueta text-texto-tenue">{fecha}</span>
    </time>
  );
}

function Diferencia({ programado, real }: { programado: Dato; real: Dato }) {
  if (!programado || !real) {
    return <TableCell className="text-right text-texto-tenue tabular-nums">Pendiente</TableCell>;
  }
  const minutos = diferenciaMinutos(programado, real);
  const signo = minutos > 0 ? "+" : minutos < 0 ? "−" : "";
  return (
    <TableCell className={cn("text-right tabular-nums", minutos > 0 ? "text-retraso" : "text-ok")}>
      {signo}
      {Math.abs(minutos)} min
    </TableCell>
  );
}

// La cancelación prevalece aunque el tramo también tenga retraso.
const cancelado = estadoTramo({ estado: "cancelado", con_retraso: false });

export function TablaProgramadoVsReal({
  tramos,
  tramo,
  alCambiar,
  ocultarMonitorista,
}: PropsDeTablaProgramadoVsReal) {
  const seleccionado = tramos.find((t) => t.tramo_numero === tramo) ?? tramoEnCurso(tramos);
  if (!seleccionado) return null;
  const ruta = rutaDeTramo(seleccionado);
  const via = seleccionado.ruta?.trim();
  const instrucciones = seleccionado.instrucciones?.trim();
  const monitorista = ocultarMonitorista ? undefined : seleccionado.operador_monitoreo?.trim();

  return (
    <Tarjeta tono="hoja" aria-label="Programado vs. real" className="wrap-anywhere">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h2 className="text-titulo-tarjeta">Programado vs. real</h2>
        {tramos.length > 1 && (
          <Segmentado
            opciones={tramos.map((t) => ({
              valor: t.tramo_numero,
              texto: `Tramo ${t.tramo_numero}`,
            }))}
            valor={seleccionado.tramo_numero}
            alCambiar={alCambiar}
          />
        )}
      </div>
      <div className="flex flex-wrap items-center gap-3 text-cuerpo-chico text-texto-2">
        <p>
          {ruta}
          {via && via !== ruta.trim() ? " · " + via : null}
        </p>
        {seleccionado.estado === "cancelado" && (
          <ChipEstado tono={cancelado.tono} icono={cancelado.icono}>
            {cancelado.texto}
          </ChipEstado>
        )}
        {monitorista && (
          <span>
            Monitorista <strong>{monitorista}</strong>
          </span>
        )}
      </div>
      <div className="min-w-0 overflow-hidden rounded-tarjeta border border-borde">
        <Table aria-label="Horarios por hito" className="min-w-128">
          <TableHeader className="whitespace-nowrap">
            <TableRow className="hover:bg-tarjeta">
              <TableHead scope="col">Hito</TableHead>
              <TableHead scope="col" className="text-right">
                Programado
              </TableHead>
              <TableHead scope="col" className="text-right">
                Real
              </TableHead>
              <TableHead scope="col" className="text-right">
                Diferencia
              </TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {hitos(seleccionado).map(([nombre, lugar, programado, real]) => (
              <TableRow key={nombre}>
                <TableHead scope="row" className="min-w-36 py-3 text-texto">
                  {nombre}
                  <span className="block text-etiqueta font-normal text-texto-tenue">
                    {lugar?.trim() || "—"}
                  </span>
                </TableHead>
                <TableCell className="text-right whitespace-nowrap tabular-nums">
                  <HoraConFecha valor={programado} />
                </TableCell>
                <TableCell className="text-right whitespace-nowrap tabular-nums">
                  <HoraConFecha valor={real} />
                </TableCell>
                <Diferencia programado={programado} real={real} />
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </div>
      {instrucciones && (
        <Aviso tono="info" titulo="Instrucciones">
          {instrucciones}
        </Aviso>
      )}
    </Tarjeta>
  );
}
