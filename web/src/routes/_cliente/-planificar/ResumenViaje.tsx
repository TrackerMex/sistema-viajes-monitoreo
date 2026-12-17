// R56: resumen del viaje y lista de validaciones en vivo.
import { CircleAlert, CircleCheck } from "lucide-react";
import { useRef, type ReactNode } from "react";

import { ZONA_HORARIA, fechaDeInicio } from "../../../lib/dominio/fechas";
import type { DatosDeProgramacion } from "../../../lib/dominio/programacion";
import { Boton } from "../../../lib/ui/Boton";
import { Tarjeta } from "../../../lib/ui/Tarjeta";
import type { Empalme } from "./apiPlanificar";
import { diaDeFecha, diaMesCorto, textoDeHorario } from "./textos";

function horaCorta(hora: string): string {
  return hora.slice(0, 5);
}

interface PropsDeResumen {
  datos: DatosDeProgramacion;
  /** Número real de cada tramo (`tramo_numero`); sin él se enumera desde 1. */
  numeros?: readonly number[] | undefined;
  unidadTexto: string;
  operadorTexto: string;
}

export function ResumenViaje({ datos, numeros, unidadTexto, operadorTexto }: PropsDeResumen) {
  return (
    <Tarjeta
      tono="acento"
      como="section"
      aria-label="Resumen del viaje"
      className="flex min-w-0 flex-col gap-3"
    >
      <h2 className="text-seccion text-texto">Resumen del viaje</h2>
      <dl className="flex min-w-0 flex-col gap-2 text-cuerpo-chico text-texto">
        <div className="flex min-w-0 flex-wrap gap-x-2">
          <dt className="text-texto-tenue">Folio</dt>
          <dd className="min-w-0 break-words">{datos.folio.trim() || "Sin folio"}</dd>
        </div>
        <div className="flex min-w-0 flex-wrap gap-x-2">
          <dt className="text-texto-tenue">Fecha de inicio</dt>
          <dd className="min-w-0 break-words">{fechaDeInicio(datos.fecha_inicio || "—")}</dd>
        </div>
        <div className="flex min-w-0 flex-wrap gap-x-2">
          <dt className="text-texto-tenue">Unidad</dt>
          <dd className="min-w-0 break-words">{unidadTexto || "Sin unidad"}</dd>
        </div>
        <div className="flex min-w-0 flex-wrap gap-x-2">
          <dt className="text-texto-tenue">Operador</dt>
          <dd className="min-w-0 break-words">{operadorTexto || "Sin operador"}</dd>
        </div>
      </dl>
      <ol className="flex min-w-0 flex-col gap-3">
        {datos.tramos.map((tramo, indice) => {
          const ruta = tramo.ruta.trim();
          const entre = `${tramo.origen.trim() || "—"} → ${tramo.destino.trim() || "—"}`;
          const horarios = [
            ["Salida de patio", tramo.salida_patio],
            ["Cita de carga", tramo.cita_carga],
            ["Salida de carga", tramo.salida_carga],
            ["Descarga", tramo.descarga],
            ...(tramo.requiere_regreso_origen && tramo.regreso_origen.hora
              ? ([["Regreso a origen", tramo.regreso_origen]] as const)
              : []),
          ] as const;
          return (
            <li key={indice} className="flex min-w-0 flex-col gap-1">
              <p className="text-cuerpo-chico font-semibold text-texto break-words">
                Tramo {numeros?.[indice] ?? indice + 1}: {ruta || entre}
              </p>
              {ruta ? <p className="text-cuerpo-chico text-texto-2 break-words">{entre}</p> : null}
              <dl className="flex min-w-0 flex-col gap-1 text-cuerpo-chico">
                {horarios.map(([etiqueta, horario]) => (
                  <div key={etiqueta} className="flex min-w-0 flex-wrap justify-between gap-x-3">
                    <dt className="text-texto-tenue">{etiqueta}</dt>
                    <dd className="text-texto-2 tabular-nums">{textoDeHorario(horario)}</dd>
                  </div>
                ))}
              </dl>
            </li>
          );
        })}
      </ol>
    </Tarjeta>
  );
}

export type EstadoDisponibilidad =
  | { estado: "sin_datos"; falta: string }
  | { estado: "comprobando" }
  | { estado: "disponible" }
  | { estado: "error" }
  | { estado: "empalme"; empalme: Empalme };

export function textoEmpalme(empalme: Empalme): string {
  const inicio = new Date(empalme.ocupacion_inicio);
  const fin = new Date(empalme.ocupacion_fin);
  const horas = `${horaCorta(
    new Intl.DateTimeFormat("es-MX", {
      timeZone: ZONA_HORARIA,
      hour: "2-digit",
      minute: "2-digit",
      hourCycle: "h23",
    }).format(inicio),
  )} a ${horaCorta(
    new Intl.DateTimeFormat("es-MX", {
      timeZone: ZONA_HORARIA,
      hour: "2-digit",
      minute: "2-digit",
      hourCycle: "h23",
    }).format(fin),
  )}`;
  const sujeto =
    empalme.motivo === "operador" && empalme.operador
      ? `El operador ${empalme.operador}`
      : `La unidad ${empalme.economico}`;
  if (empalme.estimada)
    return `${sujeto} ya tiene el viaje ${empalme.folio} y ocupa el ${diaMesCorto(empalme.ocupacion_inicio)} completo.`;
  return `${sujeto} ya tiene el viaje ${empalme.folio} de ${horas} del ${diaMesCorto(empalme.ocupacion_inicio)}`;
}

interface PropsDeValidaciones {
  horariosEnOrden: boolean;
  tramoFueraDeOrden?: number | undefined;
  tramoIncompleto?: number | undefined;
  /** Fechas (`AAAA-MM-DD`) de la primera salida y de inicio, si no coinciden. */
  salidaFueraDeInicio?: { salida: string; inicio: string } | undefined;
  disponibilidad: EstadoDisponibilidad;
  mensajeEmpalmeDelEnvio?: string | null | undefined;
  alReintentarDisponibilidad: () => void;
}

function Item({
  valido,
  accion,
  children,
}: {
  valido: boolean;
  accion?: ReactNode;
  children: ReactNode;
}) {
  const Icono = valido ? CircleCheck : CircleAlert;
  return (
    <li className="flex min-w-0 items-start gap-2">
      <Icono
        aria-hidden="true"
        className={`mt-1 size-5 shrink-0 ${valido ? "text-ok" : "text-retraso"}`}
      />
      <div className="flex min-w-0 flex-col items-start gap-2">
        <span className="min-w-0 text-cuerpo-chico text-texto wrap-break-word">{children}</span>
        {accion}
      </div>
    </li>
  );
}

export function ListaValidaciones(props: PropsDeValidaciones) {
  const { disponibilidad, salidaFueraDeInicio } = props;
  const listaRef = useRef<HTMLDivElement>(null);
  const textoDisponibilidad =
    props.mensajeEmpalmeDelEnvio ??
    (disponibilidad.estado === "comprobando"
      ? "Comprobando disponibilidad…"
      : disponibilidad.estado === "empalme"
        ? textoEmpalme(disponibilidad.empalme)
        : disponibilidad.estado === "sin_datos"
          ? disponibilidad.falta
          : disponibilidad.estado === "error"
            ? "No se pudo comprobar la disponibilidad."
            : "Unidad y operador disponibles");
  const disponible = !props.mensajeEmpalmeDelEnvio && disponibilidad.estado === "disponible";

  return (
    <Tarjeta
      tono="hoja"
      como="section"
      aria-label="Validaciones"
      className="flex min-w-0 flex-col gap-3"
    >
      <h2 className="text-seccion text-texto">Validaciones</h2>
      <div
        ref={listaRef}
        tabIndex={-1}
        aria-live="polite"
        className="rounded-chip outline-none focus-visible:foco"
      >
        <ul className="flex min-w-0 flex-col gap-2">
          <Item valido={props.horariosEnOrden && props.tramoIncompleto === undefined}>
            {props.tramoIncompleto !== undefined
              ? `Faltan horarios por capturar en el tramo ${props.tramoIncompleto}`
              : props.horariosEnOrden
                ? "Horarios en orden"
                : `Hay horarios fuera de orden en el tramo ${props.tramoFueraDeOrden ?? ""}`.trim()}
          </Item>
          {salidaFueraDeInicio ? (
            <Item valido={false}>
              La salida de patio es el {diaDeFecha(salidaFueraDeInicio.salida)} y la fecha de inicio
              es el {diaDeFecha(salidaFueraDeInicio.inicio)}
            </Item>
          ) : null}
          <Item
            valido={disponible}
            accion={
              !props.mensajeEmpalmeDelEnvio && disponibilidad.estado === "error" ? (
                <Boton
                  variante="borde"
                  onClick={() => {
                    // El botón desaparece mientras se comprueba: el foco se queda en la lista.
                    listaRef.current?.focus();
                    props.alReintentarDisponibilidad();
                  }}
                >
                  Reintentar
                </Boton>
              ) : undefined
            }
          >
            {textoDisponibilidad}
          </Item>
        </ul>
      </div>
    </Tarjeta>
  );
}
