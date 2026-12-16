// R56: resumen del viaje y lista de validaciones en vivo.
import { CircleAlert, CircleCheck } from "lucide-react";
import type { ReactNode } from "react";

import { ZONA_HORARIA, fechaDeInicio } from "../../../lib/dominio/fechas";
import type { DatosDeProgramacion } from "../../../lib/dominio/programacion";
import { Tarjeta } from "../../../lib/ui/Tarjeta";
import type { Empalme } from "./apiPlanificar";

const formatoDiaMes = new Intl.DateTimeFormat("es-MX", {
  timeZone: ZONA_HORARIA,
  day: "numeric",
  month: "short",
});

export function diaMesCorto(instante: string): string {
  const texto = formatoDiaMes.format(new Date(instante)).replace(/\.$/, "");
  return `${texto}.`;
}

function horaCorta(hora: string): string {
  return hora.slice(0, 5);
}

interface PropsDeResumen {
  datos: DatosDeProgramacion;
  unidadTexto: string;
  operadorTexto: string;
}

export function ResumenViaje({ datos, unidadTexto, operadorTexto }: PropsDeResumen) {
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
            tramo.salida_patio.hora,
            tramo.cita_carga.hora,
            tramo.salida_carga.hora,
            tramo.descarga.hora,
          ]
            .map((hora) => (hora ? horaCorta(hora) : "—"))
            .join(" → ");
          return (
            <li key={indice} className="flex min-w-0 flex-col gap-1">
              <p className="text-cuerpo-chico font-semibold text-texto break-words">
                Tramo {indice + 1}: {ruta || entre}
              </p>
              {ruta ? <p className="text-cuerpo-chico text-texto-2 break-words">{entre}</p> : null}
              <p className="text-cuerpo-chico text-texto-2 tabular-nums break-words">{horarios}</p>
              {tramo.requiere_regreso_origen && tramo.regreso_origen.hora ? (
                <p className="text-cuerpo-chico text-texto-2 tabular-nums break-words">
                  Regreso a origen {horaCorta(tramo.regreso_origen.hora)}
                </p>
              ) : null}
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
  disponibilidad: EstadoDisponibilidad;
  mensajeEmpalmeDelEnvio?: string | null | undefined;
}

function Item({ valido, children }: { valido: boolean; children: ReactNode }) {
  const Icono = valido ? CircleCheck : CircleAlert;
  return (
    <li className="flex min-w-0 items-start gap-2">
      <Icono
        aria-hidden="true"
        className={`mt-1 size-5 shrink-0 ${valido ? "text-ok" : "text-retraso"}`}
      />
      <span className="min-w-0 text-cuerpo-chico text-texto wrap-break-word">{children}</span>
    </li>
  );
}

export function ListaValidaciones(props: PropsDeValidaciones) {
  const { disponibilidad } = props;
  const textoDisponibilidad =
    props.mensajeEmpalmeDelEnvio ??
    (disponibilidad.estado === "comprobando"
      ? "Comprobando disponibilidad…"
      : disponibilidad.estado === "empalme"
        ? textoEmpalme(disponibilidad.empalme)
        : disponibilidad.estado === "sin_datos"
          ? disponibilidad.falta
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
      <div aria-live="polite">
        <ul className="flex min-w-0 flex-col gap-2">
          <Item valido={props.horariosEnOrden && props.tramoIncompleto === undefined}>
            {props.tramoIncompleto !== undefined
              ? `Faltan horarios por capturar en el tramo ${props.tramoIncompleto}`
              : props.horariosEnOrden
                ? "Horarios en orden"
                : `Hay horarios fuera de orden en el tramo ${props.tramoFueraDeOrden ?? ""}`.trim()}
          </Item>
          <Item valido={disponible}>{textoDisponibilidad}</Item>
        </ul>
      </div>
    </Tarjeta>
  );
}
