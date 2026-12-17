// R53: tarjeta de un tramo con ruta frecuente, lugares, horarios
// programados, regreso a origen e instrucciones.
import { Trash2 } from "lucide-react";
import type { ReactNode, Ref } from "react";

import type { HorarioCapturado, TramoFormulario } from "../../../lib/dominio/programacion";
import { Aviso } from "../../../lib/ui/Aviso";
import { Boton } from "../../../lib/ui/Boton";
import { Campo } from "../../../lib/ui/Campo";
import { Casilla } from "../../../lib/ui/Casilla";
import { EnlaceBoton } from "../../../lib/ui/EnlaceBoton";
import { Tarjeta } from "../../../lib/ui/Tarjeta";

export type CampoDeTramo =
  | "ruta"
  | "origen"
  | "lugar_carga"
  | "destino"
  | "instrucciones"
  | "salida_patio"
  | "cita_carga"
  | "salida_carga"
  | "descarga"
  | "regreso_origen";

const HORARIOS: Array<{
  campo: "salida_patio" | "cita_carga" | "salida_carga" | "descarga";
  etiqueta: string;
}> = [
  { campo: "salida_patio", etiqueta: "Salida de patio" },
  { campo: "cita_carga", etiqueta: "Cita de carga" },
  { campo: "salida_carga", etiqueta: "Salida de carga" },
  { campo: "descarga", etiqueta: "Descarga" },
];

// Fecha y hora de un horario: una junto a la otra y, en celular, una bajo la
// otra a todo el ancho (R63). Lado a lado comparten las filas de etiqueta,
// control y error: quedan a la misma altura aunque solo una etiqueta se parta en
// dos líneas o solo un campo tenga error.
const FECHA_Y_HORA = "grid min-w-0 grid-cols-1 gap-x-4 gap-y-3 sm:grid-cols-2 sm:gap-y-0";
const EN_FILAS_COMUNES =
  "sm:row-span-3 sm:grid sm:grid-rows-subgrid sm:gap-y-0 sm:[&>*+*]:mt-2 sm:[&>label]:self-end";

interface Props {
  numero: number;
  /** Recibe el foco al quitar el tramo vecino (R63). */
  tituloRef?: Ref<HTMLHeadingElement>;
  tramo: TramoFormulario;
  deshabilitado: boolean;
  /** Sin editar: tramo no corregible en modo corregir (R62). */
  soloLectura?: boolean;
  causa?: string | null;
  mostrarSolicitud?: boolean;
  puedeQuitar: boolean;
  errores: Partial<Record<CampoDeTramo, string>>;
  buscador?: ReactNode;
  alCambiarTexto: (
    campo: "ruta" | "origen" | "lugar_carga" | "destino" | "instrucciones",
    valor: string,
  ) => void;
  alCambiarHorario: (campo: CampoDeTramo, subcampo: "fecha" | "hora", valor: string) => void;
  alCambiarRegreso: (marcada: boolean) => void;
  alSalir?: (campo: CampoDeTramo) => void;
  alQuitar: () => void;
}

export function TarjetaTramo(props: Props) {
  const { tramo, errores, deshabilitado, soloLectura = false } = props;
  const bloqueado = deshabilitado || soloLectura;

  const horario = (campo: (typeof HORARIOS)[number]["campo"], etiqueta: string) => (
    <div className={FECHA_Y_HORA} key={campo}>
      <Campo
        tipo="fecha"
        className={EN_FILAS_COMUNES}
        etiqueta={`${etiqueta} (fecha)`}
        name={`${campo}-fecha`}
        obligatorio
        disabled={bloqueado}
        value={tramo[campo].fecha}
        onChange={(evento) => props.alCambiarHorario(campo, "fecha", evento.target.value)}
        onBlur={() => props.alSalir?.(campo)}
      />
      <Campo
        tipo="hora"
        className={EN_FILAS_COMUNES}
        etiqueta={`${etiqueta} (hora)`}
        name={`${campo}-hora`}
        obligatorio
        disabled={bloqueado}
        error={errores[campo]}
        value={tramo[campo].hora}
        onChange={(evento) => props.alCambiarHorario(campo, "hora", evento.target.value)}
        onBlur={() => props.alSalir?.(campo)}
      />
    </div>
  );

  const regreso: HorarioCapturado = tramo.regreso_origen;

  return (
    <Tarjeta
      tono="normal"
      como="section"
      aria-label={`Tramo ${props.numero}`}
      className="flex min-w-0 flex-col gap-4"
    >
      <div className="flex min-w-0 flex-wrap items-center justify-between gap-2">
        <h2
          ref={props.tituloRef}
          tabIndex={-1}
          className="rounded-campo text-seccion text-texto outline-none focus-visible:foco"
        >
          Tramo {props.numero}
        </h2>
        {props.puedeQuitar && !soloLectura ? (
          <Boton variante="texto" icono={Trash2} disabled={deshabilitado} onClick={props.alQuitar}>
            Quitar tramo {props.numero}
          </Boton>
        ) : null}
      </div>

      {props.causa ? (
        <Aviso
          tono="info"
          acciones={
            props.mostrarSolicitud ? (
              <EnlaceBoton variante="enlace" to="/mis-solicitudes">
                Pedir solicitud de edición
              </EnlaceBoton>
            ) : undefined
          }
        >
          {props.causa}
        </Aviso>
      ) : null}

      {props.buscador}
      <div className="grid min-w-0 grid-cols-1 gap-4 sm:grid-cols-2">
        <Campo
          tipo="texto"
          etiqueta="Ruta"
          name="ruta"
          disabled={bloqueado}
          error={errores.ruta}
          maxLength={100}
          value={tramo.ruta}
          onChange={(evento) => props.alCambiarTexto("ruta", evento.target.value)}
          onBlur={() => props.alSalir?.("ruta")}
        />
        <Campo
          tipo="texto"
          etiqueta="Origen"
          name="origen"
          obligatorio
          disabled={bloqueado}
          error={errores.origen}
          maxLength={255}
          value={tramo.origen}
          onChange={(evento) => props.alCambiarTexto("origen", evento.target.value)}
          onBlur={() => props.alSalir?.("origen")}
        />
        <Campo
          tipo="texto"
          etiqueta="Lugar de carga"
          name="lugar_carga"
          disabled={bloqueado}
          error={errores.lugar_carga}
          maxLength={255}
          value={tramo.lugar_carga}
          onChange={(evento) => props.alCambiarTexto("lugar_carga", evento.target.value)}
          onBlur={() => props.alSalir?.("lugar_carga")}
        />
        <Campo
          tipo="texto"
          etiqueta="Destino"
          name="destino"
          obligatorio
          disabled={bloqueado}
          error={errores.destino}
          maxLength={255}
          value={tramo.destino}
          onChange={(evento) => props.alCambiarTexto("destino", evento.target.value)}
          onBlur={() => props.alSalir?.("destino")}
        />
      </div>

      <fieldset className="flex min-w-0 flex-col gap-4">
        <legend className="mb-4 text-seccion text-texto">Horarios programados</legend>
        {HORARIOS.map(({ campo, etiqueta }) => horario(campo, etiqueta))}
        <Casilla
          etiqueta="Requiere regreso a origen"
          marcada={tramo.requiere_regreso_origen}
          deshabilitado={bloqueado}
          alCambiar={props.alCambiarRegreso}
        />
        {tramo.requiere_regreso_origen ? (
          <div className={FECHA_Y_HORA}>
            <Campo
              tipo="fecha"
              className={EN_FILAS_COMUNES}
              etiqueta="Regreso a origen (fecha)"
              name="regreso-fecha"
              disabled={bloqueado}
              value={regreso.fecha}
              onChange={(evento) =>
                props.alCambiarHorario("regreso_origen", "fecha", evento.target.value)
              }
              onBlur={() => props.alSalir?.("regreso_origen")}
            />
            <Campo
              tipo="hora"
              className={EN_FILAS_COMUNES}
              etiqueta="Regreso a origen (hora)"
              name="regreso-hora"
              disabled={bloqueado}
              error={errores.regreso_origen}
              value={regreso.hora}
              onChange={(evento) =>
                props.alCambiarHorario("regreso_origen", "hora", evento.target.value)
              }
              onBlur={() => props.alSalir?.("regreso_origen")}
            />
          </div>
        ) : null}
      </fieldset>

      <Campo
        tipo="multilinea"
        etiqueta="Instrucciones para el operador"
        name="instrucciones"
        disabled={bloqueado}
        error={errores.instrucciones}
        maxLength={2000}
        rows={3}
        value={tramo.instrucciones}
        onChange={(evento) => props.alCambiarTexto("instrucciones", evento.target.value)}
        onBlur={() => props.alSalir?.("instrucciones")}
      />
    </Tarjeta>
  );
}
