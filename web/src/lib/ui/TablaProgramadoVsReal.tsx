import { estadoTramo } from "../dominio/estados";
import { formatearFechaHora } from "../dominio/fechas";
import { diferenciaMinutos, type Tramo } from "../dominio/viajes";
import { cn } from "../utils";
import { Aviso } from "./Aviso";
import { ChipEstado } from "./ChipEstado";
import { Segmentado } from "./Segmentado";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "./shadcn/table";
import { Tarjeta } from "./Tarjeta";

/**
 * Lo mínimo que esta tabla lee de un tramo: el `Tramo` completo del contrato
 * lo cumple, y la vista pública puede quedarse con estos campos (R10 de
 * enlace-publico-seguimiento), sin `instrucciones` ni `operador_monitoreo`.
 */
export interface TramoDeTabla {
  tramo_numero: number;
  estado?: Tramo["estado"] | undefined;
  con_retraso?: boolean | undefined;
  ruta?: string | null | undefined;
  origen?: string | null | undefined;
  lugar_carga?: string | null | undefined;
  destino?: string | null | undefined;
  instrucciones?: string | null | undefined;
  operador_monitoreo?: string | null | undefined;
  requiere_regreso_origen?: boolean | undefined;
  salida_patio?: string | null | undefined;
  cita_carga?: string | null | undefined;
  salida_carga?: string | null | undefined;
  descarga_programada?: string | null | undefined;
  salida_patio_real?: string | null | undefined;
  cita_carga_real?: string | null | undefined;
  salida_carga_real?: string | null | undefined;
  descarga_real?: string | null | undefined;
  regreso_origen_programado?: string | null | undefined;
  regreso_origen_real?: string | null | undefined;
}

export interface PropsDeTablaProgramadoVsReal {
  tramos: readonly TramoDeTabla[];
  tramo?: number | undefined;
  alCambiar: (numero: number) => void;
  ocultarMonitorista: boolean;
  /**
   * Versión apilada en celular (vista pública, R10): bajo `sm` se lee por hito
   * sin desplazar hacia los lados. Por defecto no: detalle y Mis viajes quedan
   * exactamente como están.
   */
  apiladaEnMovil?: boolean | undefined;
}

type Dato = string | null | undefined;
type Hito = [nombre: string, lugar: Dato, programado: Dato, real: Dato];

function hitos(t: TramoDeTabla) {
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

function ContenidoDiferencia({ programado, real }: { programado: Dato; real: Dato }) {
  if (!programado || !real) {
    return <span className="text-texto-tenue">Pendiente</span>;
  }
  const minutos = diferenciaMinutos(programado, real);
  const signo = minutos > 0 ? "+" : minutos < 0 ? "−" : "";
  return (
    <span className={cn("tabular-nums", minutos > 0 ? "text-retraso" : "text-ok")}>
      {signo}
      {Math.abs(minutos)} min
    </span>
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
  apiladaEnMovil = false,
}: PropsDeTablaProgramadoVsReal) {
  const seleccionado =
    tramos.find((t) => t.tramo_numero === tramo) ??
    tramos.find((t) => t.estado === "en_curso") ??
    tramos.find((t) => t.estado === "pendiente") ??
    tramos.at(-1);
  if (!seleccionado) return null;
  const ruta =
    seleccionado.origen && seleccionado.destino
      ? `${seleccionado.origen} → ${seleccionado.destino}`
      : seleccionado.ruta || seleccionado.origen || seleccionado.destino || "Sin ruta registrada";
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
      {apiladaEnMovil ? (
        <ul
          className="flex min-w-0 flex-col gap-5 sm:hidden"
          aria-label="Programado, real y diferencia por hito"
        >
          {hitos(seleccionado).map(([nombre, lugar, programado, real]) => (
            <li key={nombre} className="min-w-0">
              <p className="text-cuerpo font-medium text-texto">
                {nombre}{" "}
                <span className="text-etiqueta font-normal text-texto-tenue">
                  {lugar?.trim() || "—"}
                </span>
              </p>
              <dl className="mt-1 flex flex-col gap-1 text-cuerpo-chico">
                <div className="flex items-baseline justify-between gap-3">
                  <dt className="text-texto-2">Programado</dt>
                  <dd className="text-right tabular-nums">
                    <HoraConFecha valor={programado} />
                  </dd>
                </div>
                <div className="flex items-baseline justify-between gap-3">
                  <dt className="text-texto-2">Real</dt>
                  <dd className="text-right tabular-nums">
                    <HoraConFecha valor={real} />
                  </dd>
                </div>
                <div className="flex items-baseline justify-between gap-3">
                  <dt className="text-texto-2">Diferencia</dt>
                  <dd className="text-right">
                    <ContenidoDiferencia programado={programado} real={real} />
                  </dd>
                </div>
              </dl>
            </li>
          ))}
        </ul>
      ) : null}
      <div
        className={cn(
          "min-w-0 overflow-hidden rounded-tarjeta border border-borde",
          apiladaEnMovil && "hidden sm:block",
        )}
      >
        <Table aria-label="Horarios por hito" className="min-w-128">
          <TableHeader>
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
                <TableCell className="min-w-28 text-right tabular-nums">
                  <HoraConFecha valor={programado} />
                </TableCell>
                <TableCell className="min-w-28 text-right tabular-nums">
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
