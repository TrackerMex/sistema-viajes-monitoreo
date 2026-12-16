// Registrar incidencia de un tramo (migracion-escritura-monitoreo, R18 y
// R31): botón «Registrar incidencia» que abre el diálogo con folio, ruta y
// tramo identificados. Al guardar hace POST con tipo, fecha y hora del
// hecho (CDMX), severidad, dirección y notas opcionales; la fase, la
// confirmación, el reintento y la recarga los resuelve `useOperacion`, y
// su aviso se ve dentro del diálogo y sigue fuera cuando este se cierra.
import { useId, useRef, useState, type FormEvent } from "react";

import { useOperacion } from "../api/operacion";
import type { components } from "../api/tipos";
import type { ClienteApi } from "../auth/api";
import { cn } from "../utils";
import { Boton } from "./Boton";
import { Campo } from "./Campo";
import { Dialogo } from "./Dialogo";

export type Viaje = components["schemas"]["Viaje"];
export type Tramo = components["schemas"]["Tramo"];

export type Severidad = "alta" | "media" | "baja";

const SEVERIDADES: { valor: Severidad; etiqueta: string }[] = [
  { valor: "alta", etiqueta: "Alta" },
  { valor: "media", etiqueta: "Media" },
  { valor: "baja", etiqueta: "Baja" },
];

function combinar(fecha: string, hora: string): string {
  return `${fecha}T${hora.length === 5 ? `${hora}:00` : hora}-06:00`;
}

export function RegistrarIncidencia({
  api,
  viaje,
  tramo,
  version,
}: {
  api: ClienteApi;
  viaje: Viaje;
  tramo: Tramo;
  version: string;
}) {
  const { enviar, guardando, aviso, deshabilitado } = useOperacion(api);
  const disparador = useRef<HTMLButtonElement>(null);
  const idNotas = useId();
  const [abierto, setAbierto] = useState(false);
  const [tipo, setTipo] = useState("");
  const [fecha, setFecha] = useState("");
  const [hora, setHora] = useState("");
  const [severidad, setSeveridad] = useState<Severidad>("media");
  const [direccion, setDireccion] = useState("");
  const [notas, setNotas] = useState("");
  const [errorTipo, setErrorTipo] = useState<string | undefined>(undefined);
  const [errorFecha, setErrorFecha] = useState<string | undefined>(undefined);

  const ruta =
    tramo.ruta?.trim() ||
    [tramo.origen?.trim(), tramo.destino?.trim()].filter(Boolean).join(" → ") ||
    null;

  const cerrar = (siguiente: boolean) => {
    setAbierto(siguiente);
    if (!siguiente) {
      setTipo("");
      setFecha("");
      setHora("");
      setSeveridad("media");
      setDireccion("");
      setNotas("");
      setErrorTipo(undefined);
      setErrorFecha(undefined);
    }
  };

  const alEnviar = async (evento: FormEvent) => {
    evento.preventDefault();
    if (deshabilitado || guardando) return;

    const tipoLimpio = tipo.trim();
    let valido = true;
    if (!tipoLimpio) {
      setErrorTipo("Escribe el tipo de incidencia.");
      valido = false;
    } else {
      setErrorTipo(undefined);
    }
    if (Boolean(fecha) !== Boolean(hora)) {
      setErrorFecha("Completa la fecha y la hora del hecho, o deja ambas vacías.");
      valido = false;
    } else if (!fecha) {
      setErrorFecha("Escribe la fecha y la hora del hecho.");
      valido = false;
    } else {
      setErrorFecha(undefined);
    }
    if (!valido) return;

    const cuerpo: {
      tipo: string;
      fecha: string;
      severidad: Severidad;
      direccion?: string;
      notas?: string;
    } = {
      tipo: tipoLimpio,
      fecha: combinar(fecha, hora),
      severidad,
    };
    if (direccion.trim()) cuerpo.direccion = direccion.trim();
    if (notas.trim()) cuerpo.notas = notas.trim();

    const guardada = await enviar(
      "POST",
      `/api/v2/viajes/${viaje.id}/tramos/${tramo.id}/incidencias`,
      version,
      cuerpo,
      `Incidencia registrada en el viaje ${viaje.folio}.`,
    );
    if (guardada) cerrar(false);
  };

  return (
    <>
      <Boton
        ref={disparador}
        type="button"
        variante="borde"
        disabled={deshabilitado}
        onClick={() => setAbierto(true)}
      >
        Registrar incidencia
      </Boton>
      {abierto ? null : aviso}
      <Dialogo
        titulo="Registrar incidencia"
        abierto={abierto}
        alCambiar={cerrar}
        devolverFoco={disparador}
      >
        <form onSubmit={alEnviar} className="flex min-w-0 flex-col gap-4" noValidate>
          <p className="min-w-0 text-cuerpo-chico text-texto-2 wrap-break-word">
            {viaje.folio}
            {ruta ? ` · ${ruta}` : ""} · Tramo {tramo.tramo_numero}
          </p>
          {aviso}
          <Campo
            tipo="texto"
            etiqueta="Tipo de incidencia"
            obligatorio
            maxLength={120}
            value={tipo}
            disabled={deshabilitado || guardando}
            {...(errorTipo ? { error: errorTipo } : {})}
            onChange={(evento) => {
              setTipo(evento.target.value);
              if (errorTipo) setErrorTipo(undefined);
            }}
          />
          <div className="flex min-w-0 flex-wrap items-end gap-2">
            <Campo
              tipo="fecha"
              etiqueta="Fecha del hecho"
              obligatorio
              value={fecha}
              disabled={deshabilitado || guardando}
              onChange={(evento) => setFecha(evento.target.value)}
            />
            <Campo
              tipo="hora"
              etiqueta="Hora del hecho"
              obligatorio
              value={hora}
              disabled={deshabilitado || guardando}
              {...(errorFecha ? { error: errorFecha } : {})}
              onChange={(evento) => {
                setHora(evento.target.value);
                if (errorFecha) setErrorFecha(undefined);
              }}
            />
          </div>
          <Campo
            tipo="seleccion"
            etiqueta="Severidad"
            value={severidad}
            disabled={deshabilitado || guardando}
            onChange={(evento) => setSeveridad(evento.target.value as Severidad)}
          >
            {SEVERIDADES.map(({ valor, etiqueta }) => (
              <option key={valor} value={valor}>
                {etiqueta}
              </option>
            ))}
          </Campo>
          <Campo
            tipo="texto"
            etiqueta="Dirección"
            ayuda="Opcional."
            maxLength={255}
            value={direccion}
            disabled={deshabilitado || guardando}
            onChange={(evento) => setDireccion(evento.target.value)}
          />
          <div className="flex min-w-0 flex-col gap-1">
            <label htmlFor={idNotas} className="font-semibold text-texto">
              Notas
            </label>
            <textarea
              id={idNotas}
              name="notas"
              value={notas}
              disabled={deshabilitado || guardando}
              maxLength={4000}
              onChange={(evento) => setNotas(evento.target.value)}
              className={cn(
                "min-h-24 w-full min-w-0 rounded-campo border border-borde-control bg-control px-3 py-2",
                "text-cuerpo text-texto wrap-break-word focus-visible:foco",
              )}
            />
          </div>
          <div className="flex flex-wrap justify-end gap-2">
            <Boton
              type="button"
              variante="texto"
              disabled={guardando}
              onClick={() => cerrar(false)}
            >
              Cancelar
            </Boton>
            <Boton
              type="submit"
              variante="principal"
              cargando={guardando}
              disabled={deshabilitado && !guardando}
            >
              Guardar incidencia
            </Boton>
          </div>
        </form>
      </Dialogo>
    </>
  );
}
