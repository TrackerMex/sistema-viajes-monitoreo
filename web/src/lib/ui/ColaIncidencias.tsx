// Cola de incidencias de tracker (migracion-escritura-monitoreo, R21, R32
// y R35): tarjetas filtrables por origen y estado, con contador de activas,
// paginación y acciones «Dar seguimiento», «Resolver» y anulación motivada
// con confirmación. El aviso de la operación va dentro del diálogo mientras
// está abierto y fuera de él al cerrarlo. Sin permiso de escritura o en
// convivencia, `deshabilitado` bloquea las acciones (R34).
import { CircleAlert, CircleCheck, Hourglass, type LucideIcon } from "lucide-react";
import { useEffect, useId, useRef, useState, type FormEvent, type ReactNode } from "react";

import { ETIQUETAS_ESTADO_INCIDENCIA } from "../dominio/estados";
import { formatearFechaHora } from "../dominio/fechas";
import type { TonoChip } from "./ChipEstado";
import { Boton } from "./Boton";
import { ChipEstado } from "./ChipEstado";
import { Dialogo } from "./Dialogo";
import { EnlaceBoton } from "./EnlaceBoton";
import { Filtros } from "./Filtros";
import { Tarjeta } from "./Tarjeta";
import { Vacio } from "./Vacio";

export type OrigenIncidencia = "viaje" | "seguimiento";
export type EstadoIncidencia = "abierta" | "en_seguimiento" | "resuelta";
export type FiltroEstadoIncidencia =
  | "activas"
  | "abiertas"
  | "en_seguimiento"
  | "resueltas"
  | "todas";

/** Fila de `GET /api/v2/incidencias`; los campos no disponibles llegan `null`. */
export interface IncidenciaEnCola {
  id: number;
  origen: OrigenIncidencia;
  estado: EstadoIncidencia;
  importada: boolean;
  version: string;
  folio: string | null;
  unidad: string | null;
  tipo: string;
  severidad: string | null;
  fecha: string | null;
  direccion: string | null;
  notas: string | null;
  viaje_id: number | null;
  tramo_id: number | null;
  tramo_numero: number | null;
  despacho_id: number | null;
  fecha_programada: string | null;
}

export interface PropsDeColaIncidencias {
  datos: {
    incidencias: IncidenciaEnCola[];
    total: number;
    activas: number;
    pagina: number;
    limite: number;
  };
  origen: OrigenIncidencia;
  filtro: FiltroEstadoIncidencia;
  /** Aviso de la operación (error/éxito): dentro del diálogo si hay uno abierto. */
  aviso: ReactNode;
  /** Incluye «guardando» cuando viene de `useOperacion`: bloquea las acciones. */
  deshabilitado: boolean;
  /** Hay un envío en curso: solo el botón pulsado muestra el indicador (R36). */
  guardando: boolean;
  alCambiarOrigen: (origen: OrigenIncidencia) => void;
  alCambiarFiltro: (filtro: FiltroEstadoIncidencia) => void;
  alPaginar: (pagina: number) => void;
  alDarSeguimiento: (incidencia: IncidenciaEnCola) => Promise<boolean>;
  alResolver: (incidencia: IncidenciaEnCola) => Promise<boolean>;
  /** Anula con motivo; `true` confirma y cierra el diálogo. */
  alAnular: (incidencia: IncidenciaEnCola, motivo: string) => Promise<boolean>;
}

const ESTADOS: Record<EstadoIncidencia, { texto: string; tono: TonoChip; icono: LucideIcon }> = {
  abierta: { texto: ETIQUETAS_ESTADO_INCIDENCIA.abierta!, tono: "retraso", icono: CircleAlert },
  en_seguimiento: {
    texto: ETIQUETAS_ESTADO_INCIDENCIA.en_seguimiento!,
    tono: "neutro",
    icono: Hourglass,
  },
  resuelta: { texto: ETIQUETAS_ESTADO_INCIDENCIA.resuelta!, tono: "ok", icono: CircleCheck },
};

const FILTROS_DE_ESTADO = [
  { valor: "activas", texto: "Activas" },
  { valor: "abiertas", texto: "Abiertas" },
  { valor: "en_seguimiento", texto: "En seguimiento" },
  { valor: "resueltas", texto: "Resueltas" },
  { valor: "todas", texto: "Todas" },
] as const;

export function ColaIncidencias({
  datos,
  origen,
  filtro,
  aviso,
  deshabilitado,
  guardando,
  alCambiarOrigen,
  alCambiarFiltro,
  alPaginar,
  alDarSeguimiento,
  alResolver,
  alAnular,
}: PropsDeColaIncidencias) {
  const [anulando, setAnulando] = useState<IncidenciaEnCola | null>(null);
  // Solo el botón pulsado muestra el indicador mientras su envío va en curso.
  const [accionEnCurso, setAccionEnCurso] = useState<{
    origen: OrigenIncidencia;
    id: number;
    tipo: "seguimiento" | "resolver";
  } | null>(null);
  const [motivo, setMotivo] = useState("");
  const [errorMotivo, setErrorMotivo] = useState<string | undefined>(undefined);
  const disparador = useRef<HTMLButtonElement>(null);
  const idMotivo = useId();

  const totalPaginas = Math.max(1, Math.ceil(datos.total / Math.max(1, datos.limite)));
  const paginaActual = Math.min(Math.max(1, datos.pagina), totalPaginas);

  const cerrarAnulacion = (siguiente: boolean) => {
    if (!siguiente) {
      setAnulando(null);
      setMotivo("");
      setErrorMotivo(undefined);
    }
  };

  // R37: tras una recarga, el diálogo deja de apuntar al objeto viejo:
  // adopta el vigente de la lista y conserva el motivo; si la incidencia
  // salió de la lista, se cierra sin enviar nada.
  useEffect(() => {
    if (!anulando) return;
    const fresca = datos.incidencias.find(
      (i) => i.id === anulando.id && i.origen === anulando.origen,
    );
    if (!fresca) {
      cerrarAnulacion(false);
    } else if (fresca !== anulando) {
      setAnulando(fresca);
    }
  }, [datos.incidencias, anulando]);

  const ejecutarAccion = async (
    incidencia: IncidenciaEnCola,
    tipo: "seguimiento" | "resolver",
    enviarAccion: (incidencia: IncidenciaEnCola) => Promise<boolean>,
  ) => {
    setAccionEnCurso({ origen: incidencia.origen, id: incidencia.id, tipo });
    try {
      await enviarAccion(incidencia);
    } finally {
      setAccionEnCurso(null);
    }
  };

  const alConfirmarAnulacion = async (ev: FormEvent) => {
    ev.preventDefault();
    if (!anulando || deshabilitado) return;
    const texto = motivo.trim();
    if (!texto) {
      setErrorMotivo("Escribe el motivo de la anulación antes de confirmar.");
      return;
    }
    if (await alAnular(anulando, texto)) cerrarAnulacion(false);
  };

  return (
    <div className="flex min-w-0 flex-col gap-4">
      <div className="flex min-w-0 flex-wrap items-end justify-between gap-3">
        <div className="flex min-w-0 flex-wrap gap-4">
          <Filtros
            etiqueta="Origen de la incidencia"
            opciones={[
              { valor: "viaje", texto: "Viaje" },
              { valor: "seguimiento", texto: "Seguimiento" },
            ]}
            valor={origen}
            alCambiar={(valor) => alCambiarOrigen(valor as OrigenIncidencia)}
          />
          <Filtros
            etiqueta="Estado de la incidencia"
            opciones={FILTROS_DE_ESTADO}
            valor={filtro}
            alCambiar={(valor) => alCambiarFiltro(valor as FiltroEstadoIncidencia)}
          />
        </div>
        <output aria-live="polite" className="text-cuerpo-chico text-texto-2 tabular-nums">
          {datos.activas === 1 ? "1 activa" : `${datos.activas} activas`}
        </output>
      </div>

      {anulando === null ? aviso : null}

      {datos.incidencias.length === 0 ? (
        <Vacio
          accion={
            filtro === "todas" ? undefined : (
              <Boton variante="borde" onClick={() => alCambiarFiltro("todas")}>
                Ver todas
              </Boton>
            )
          }
        >
          No hay incidencias en esta vista.
        </Vacio>
      ) : (
        <ul className="flex min-w-0 flex-col gap-3">
          {datos.incidencias.map((incidencia) => {
            const estado = ESTADOS[incidencia.estado];
            return (
              <li key={`${incidencia.origen}-${incidencia.id}`} className="min-w-0">
                <Tarjeta className="min-w-0 wrap-break-word">
                  <div className="flex min-w-0 flex-wrap items-center gap-2">
                    {incidencia.viaje_id !== null && incidencia.folio ? (
                      <EnlaceBoton
                        variante="enlace"
                        to="/viajes/$viajeId"
                        params={{ viajeId: String(incidencia.viaje_id) }}
                      >
                        {incidencia.folio}
                      </EnlaceBoton>
                    ) : (
                      <span className="min-w-0 font-semibold wrap-break-word">
                        {incidencia.folio ?? "Sin folio"}
                      </span>
                    )}
                    <ChipEstado tono={estado.tono} icono={estado.icono}>
                      {estado.texto}
                    </ChipEstado>
                    {incidencia.importada ? (
                      <span className="text-cuerpo-chico text-texto-tenue">Importada</span>
                    ) : null}
                  </div>
                  <p className="mt-1 min-w-0 wrap-break-word">
                    <strong>{incidencia.tipo}</strong>{" "}
                    <span className="text-texto-2">
                      · Severidad {incidencia.severidad ?? "sin especificar"}
                    </span>
                  </p>
                  <p className="min-w-0 text-cuerpo-chico text-texto-2 wrap-break-word">
                    {incidencia.tramo_numero !== null
                      ? `Tramo ${incidencia.tramo_numero}`
                      : incidencia.despacho_id !== null
                        ? `Despacho ${incidencia.despacho_id}`
                        : incidencia.origen === "viaje"
                          ? "Viaje"
                          : "Seguimiento"}
                    {incidencia.unidad ? ` · Unidad ${incidencia.unidad}` : ""}
                    {" · "}
                    {incidencia.fecha ? (
                      <time dateTime={incidencia.fecha} className="tabular-nums">
                        {formatearFechaHora(incidencia.fecha)}
                      </time>
                    ) : (
                      "Sin fecha"
                    )}
                  </p>
                  {incidencia.direccion ? (
                    <p className="min-w-0 text-cuerpo-chico text-texto-2 wrap-break-word">
                      {incidencia.direccion}
                    </p>
                  ) : null}
                  {incidencia.notas ? (
                    <p className="min-w-0 text-cuerpo-chico wrap-break-word">{incidencia.notas}</p>
                  ) : null}
                  <div className="mt-3 flex min-w-0 flex-wrap gap-2">
                    {incidencia.estado === "abierta" ? (
                      <Boton
                        variante="borde"
                        disabled={deshabilitado && !guardando}
                        cargando={
                          guardando &&
                          accionEnCurso?.origen === incidencia.origen &&
                          accionEnCurso?.id === incidencia.id &&
                          accionEnCurso?.tipo === "seguimiento"
                        }
                        onClick={() =>
                          void ejecutarAccion(incidencia, "seguimiento", alDarSeguimiento)
                        }
                      >
                        Dar seguimiento
                      </Boton>
                    ) : null}
                    {incidencia.estado === "en_seguimiento" ? (
                      <Boton
                        variante="principal"
                        disabled={deshabilitado && !guardando}
                        cargando={
                          guardando &&
                          accionEnCurso?.origen === incidencia.origen &&
                          accionEnCurso?.id === incidencia.id &&
                          accionEnCurso?.tipo === "resolver"
                        }
                        onClick={() => void ejecutarAccion(incidencia, "resolver", alResolver)}
                      >
                        Resolver
                      </Boton>
                    ) : null}
                    {/* R20: también se puede anular una incidencia ya resuelta. */}
                    <Boton
                      variante="texto"
                      disabled={deshabilitado}
                      onClick={(e) => {
                        // El foco debe volver a este botón exacto, no al último montado.
                        disparador.current = e.currentTarget;
                        setMotivo("");
                        setErrorMotivo(undefined);
                        setAnulando(incidencia);
                      }}
                    >
                      Anular
                    </Boton>
                  </div>
                </Tarjeta>
              </li>
            );
          })}
        </ul>
      )}

      {totalPaginas > 1 ? (
        <nav
          aria-label="Paginación de incidencias"
          className="flex flex-wrap items-center justify-between gap-3"
        >
          <Boton
            variante="borde"
            disabled={paginaActual <= 1}
            onClick={() => alPaginar(paginaActual - 1)}
          >
            Anterior
          </Boton>
          <output aria-live="polite" className="text-cuerpo-chico text-texto-2 tabular-nums">
            Página {paginaActual} de {totalPaginas}
          </output>
          <Boton
            variante="borde"
            disabled={paginaActual >= totalPaginas}
            onClick={() => alPaginar(paginaActual + 1)}
          >
            Siguiente
          </Boton>
        </nav>
      ) : null}

      <Dialogo
        titulo="Anular incidencia"
        abierto={anulando !== null}
        alCambiar={cerrarAnulacion}
        devolverFoco={disparador}
      >
        <form onSubmit={alConfirmarAnulacion} className="flex min-w-0 flex-col gap-4" noValidate>
          {aviso}
          <p className="min-w-0 text-cuerpo-chico text-texto-2 wrap-break-word">
            Se anulará la incidencia{anulando?.folio ? ` ${anulando.folio}` : ""} de tipo «
            {anulando?.tipo}». La anulación quedará en la bitácora del viaje.
          </p>
          <div className="flex min-w-0 flex-col gap-1">
            <label htmlFor={idMotivo} className="font-semibold text-texto">
              Motivo de la anulación
            </label>
            <textarea
              id={idMotivo}
              name="motivo"
              value={motivo}
              disabled={deshabilitado}
              aria-invalid={errorMotivo ? true : undefined}
              onChange={(ev) => {
                setMotivo(ev.target.value);
                if (errorMotivo) setErrorMotivo(undefined);
              }}
              className="min-h-24 w-full min-w-0 rounded-campo border border-borde-control bg-control px-3 py-2 text-cuerpo text-texto wrap-break-word focus-visible:foco"
            />
            {errorMotivo ? (
              <p className="min-w-0 text-cuerpo-chico text-retraso wrap-break-word">
                {errorMotivo}
              </p>
            ) : null}
          </div>
          <div className="flex flex-wrap justify-end gap-2">
            <Boton variante="texto" disabled={deshabilitado} onClick={() => cerrarAnulacion(false)}>
              Cancelar
            </Boton>
            <Boton
              type="submit"
              variante="destructivo"
              cargando={guardando}
              disabled={deshabilitado && !guardando}
            >
              Confirmar anulación
            </Boton>
          </div>
        </form>
      </Dialogo>
    </div>
  );
}
