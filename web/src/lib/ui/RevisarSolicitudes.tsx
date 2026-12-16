// Bandeja de solicitudes de edición para el administrador
// (migracion-escritura-monitoreo, R26-R28 y R33): compara por campo lo
// solicitado contra el valor original y el vigente, y permite revisar (con
// comentario opcional), rechazar (con motivo) o aplicar una solicitud por
// atender. Con conflicto —un valor cambió desde la solicitud— aplicar no se
// ofrece habilitado. El aviso de la operación va dentro del diálogo
// mientras está abierto y fuera de él al cerrarlo.
import { CircleCheck, CircleX, Eye, Hourglass, Ban, type LucideIcon } from "lucide-react";
import { useEffect, useId, useRef, useState, type FormEvent, type ReactNode } from "react";

import { formatearFechaHora } from "../dominio/fechas";
import { Boton } from "./Boton";
import type { TonoChip } from "./ChipEstado";
import { ChipEstado } from "./ChipEstado";
import { Dialogo } from "./Dialogo";
import { Filtros } from "./Filtros";
import { Tarjeta } from "./Tarjeta";
import { Vacio } from "./Vacio";

export type GrupoSolicitudes = "pendientes" | "atendidas";
export type DestinoRevision = "en_revision" | "rechazada";

/** Fila de `GET /api/v2/solicitudes-edicion` (solo admin): sin ids internos ocultos al cliente. */
export interface SolicitudEdicion {
  id: number;
  estado: string;
  folio: string | null;
  tramo_numero: number | null;
  cliente: string | null;
  unidad: string | null;
  motivo: string;
  campos_solicitados: Record<string, unknown>;
  valores_actuales: Record<string, unknown> | null;
  valores_aplicados: Record<string, unknown> | null;
  comentario_admin: string | null;
  created_at: string;
  reviewed_at: string | null;
  applied_at: string | null;
  despacho_id?: number | null | undefined;
  cliente_id?: number | null | undefined;
  solicitado_por?: string | null | undefined;
  revisado_por?: string | null | undefined;
  valores_vigentes?: Record<string, unknown> | null | undefined;
  tiene_conflicto?: boolean | null | undefined;
  version?: string | undefined;
}

export interface PropsDeRevisarSolicitudes {
  datos: {
    solicitudes: SolicitudEdicion[];
    pagina: number;
    limite: number;
    total: number;
    resumen?: { por_atender: number; atendidas: number } | undefined;
  };
  grupo: GrupoSolicitudes;
  /** Estado dentro del grupo; `""` es todo el grupo. */
  estado: string;
  cliente: string;
  /** Aviso de la operación (error/éxito): dentro del diálogo si hay uno abierto. */
  aviso: ReactNode;
  /** Incluye «guardando» cuando viene de `useOperacion`: bloquea las acciones. */
  deshabilitado: boolean;
  /** Hay un envío en curso: el botón de confirmar muestra el indicador (R36). */
  guardando: boolean;
  alCambiarGrupo: (grupo: GrupoSolicitudes) => void;
  alCambiarEstado: (estado: string) => void;
  alCambiarCliente: (cliente: string) => void;
  alPaginar: (pagina: number) => void;
  alVolver: () => void;
  alRevisar: (
    solicitud: SolicitudEdicion,
    destino: DestinoRevision,
    comentario: string,
  ) => Promise<boolean>;
  alAplicar: (solicitud: SolicitudEdicion, comentario: string) => Promise<boolean>;
}

const ESTADOS: Record<string, { texto: string; tono: TonoChip; icono: LucideIcon }> = {
  pendiente: { texto: "Pendiente", tono: "retraso", icono: Hourglass },
  en_revision: { texto: "En revisión", tono: "programado", icono: Eye },
  aplicada: { texto: "Aplicada", tono: "ok", icono: CircleCheck },
  rechazada: { texto: "Rechazada", tono: "riesgo", icono: CircleX },
  cancelada: { texto: "Cancelada", tono: "neutro", icono: Ban },
};

type TipoDialogo = "revisar" | "rechazar" | "aplicar";

const TEXTOS_DIALOGO: Record<TipoDialogo, { titulo: string; confirmar: string; ayuda: string }> = {
  revisar: {
    titulo: "Revisar solicitud",
    confirmar: "Confirmar revisión",
    ayuda: "La solicitud pasará a «En revisión». El comentario es opcional.",
  },
  rechazar: {
    titulo: "Rechazar solicitud",
    confirmar: "Confirmar rechazo",
    ayuda: "Escribe el motivo del rechazo: quedará en el historial del cliente.",
  },
  aplicar: {
    titulo: "Aplicar solicitud",
    confirmar: "Confirmar aplicación",
    ayuda: "Se aplicará los cambios solicitados al despacho y a su tramo vinculado.",
  },
};

function legible(clave: string): string {
  const texto = clave.replace(/_/g, " ");
  return texto.charAt(0).toUpperCase() + texto.slice(1);
}

function textoValor(valor: unknown): string {
  if (valor === null || valor === undefined) return "—";
  if (typeof valor === "boolean") return valor ? "Sí" : "No";
  if (typeof valor === "string") {
    if (/^\d{4}-\d{2}-\d{2}T/.test(valor)) {
      try {
        return formatearFechaHora(valor);
      } catch {
        return valor;
      }
    }
    return valor;
  }
  if (typeof valor === "number" || typeof valor === "bigint") return String(valor);
  return JSON.stringify(valor);
}

function esRegistro(valor: unknown): valor is Record<string, unknown> {
  return typeof valor === "object" && valor !== null && !Array.isArray(valor);
}

/**
 * Valor vigente de un campo: si el mapa vigente no está disponible o no
 * trae la clave, se señala la falta; nunca se muestra el original en su
 * lugar (design §7). Un valor presente en `null` sí es un dato: «—».
 */
function textoVigente(solicitud: SolicitudEdicion, campo: string): string {
  const vigentes = solicitud.valores_vigentes;
  if (!esRegistro(vigentes) || !(campo in vigentes)) return "Sin valor vigente";
  return textoValor(vigentes[campo]);
}

function esPorAtender(solicitud: SolicitudEdicion): boolean {
  return solicitud.estado === "pendiente" || solicitud.estado === "en_revision";
}

export function RevisarSolicitudes({
  datos,
  grupo,
  estado,
  cliente,
  aviso,
  deshabilitado,
  guardando,
  alCambiarGrupo,
  alCambiarEstado,
  alCambiarCliente,
  alPaginar,
  alVolver,
  alRevisar,
  alAplicar,
}: PropsDeRevisarSolicitudes) {
  const [dialogo, setDialogo] = useState<{ solicitud: SolicitudEdicion; tipo: TipoDialogo } | null>(
    null,
  );
  const [comentario, setComentario] = useState("");
  const [errorComentario, setErrorComentario] = useState<string | undefined>(undefined);
  const [textoCliente, setTextoCliente] = useState(cliente);
  const disparador = useRef<HTMLButtonElement>(null);
  const idComentario = useId();
  const idCliente = useId();

  useEffect(() => setTextoCliente(cliente), [cliente]);

  const totalPaginas = Math.max(1, Math.ceil(datos.total / Math.max(1, datos.limite)));
  const paginaActual = Math.min(Math.max(1, datos.pagina), totalPaginas);

  const cerrar = (siguiente: boolean) => {
    if (!siguiente) {
      setDialogo(null);
      setComentario("");
      setErrorComentario(undefined);
    }
  };

  // R37: tras una recarga (p. ej. el «Actualizar» de un 409), el diálogo
  // abierto deja de apuntar al objeto viejo: adopta el vigente de la lista
  // y conserva el comentario; si la solicitud ya fue atendida o salió de
  // la lista, se cierra sin enviar nada.
  useEffect(() => {
    if (!dialogo) return;
    const fresca = datos.solicitudes.find((s) => s.id === dialogo.solicitud.id);
    if (!fresca || !esPorAtender(fresca)) {
      cerrar(false);
    } else if (fresca !== dialogo.solicitud) {
      setDialogo({ ...dialogo, solicitud: fresca });
    }
  }, [datos.solicitudes, dialogo]);

  const abrir = (
    evento: React.MouseEvent<HTMLButtonElement>,
    solicitud: SolicitudEdicion,
    tipo: TipoDialogo,
  ) => {
    // El foco debe volver a este botón exacto, no al último montado.
    disparador.current = evento.currentTarget;
    setComentario("");
    setErrorComentario(undefined);
    setDialogo({ solicitud, tipo });
  };

  const alEnviar = async (ev: FormEvent) => {
    ev.preventDefault();
    if (!dialogo || deshabilitado) return;
    const texto = comentario.trim();
    if (dialogo.tipo === "rechazar" && !texto) {
      setErrorComentario("Escribe el motivo del rechazo antes de confirmar.");
      return;
    }
    const confirmada =
      dialogo.tipo === "aplicar"
        ? await alAplicar(dialogo.solicitud, texto)
        : await alRevisar(
            dialogo.solicitud,
            dialogo.tipo === "revisar" ? "en_revision" : "rechazada",
            texto,
          );
    if (confirmada) cerrar(false);
  };

  return (
    <div className="flex min-w-0 flex-col gap-4">
      <div className="flex min-w-0 flex-wrap items-end justify-between gap-3">
        <Filtros
          etiqueta="Grupo de solicitudes"
          opciones={[
            { valor: "pendientes", texto: "Pendientes" },
            { valor: "atendidas", texto: "Atendidas" },
          ]}
          valor={grupo}
          alCambiar={(valor) => alCambiarGrupo(valor as GrupoSolicitudes)}
        />
        <Filtros
          etiqueta="Estado de la solicitud"
          opciones={
            grupo === "pendientes"
              ? [
                  { valor: "todos", texto: "Todos" },
                  { valor: "pendiente", texto: "Pendiente" },
                  { valor: "en_revision", texto: "En revisión" },
                ]
              : [
                  { valor: "todos", texto: "Todas" },
                  { valor: "aplicada", texto: "Aplicada" },
                  { valor: "rechazada", texto: "Rechazada" },
                  { valor: "cancelada", texto: "Cancelada" },
                ]
          }
          valor={estado === "" ? "todos" : estado}
          alCambiar={(valor) => alCambiarEstado(valor === "todos" ? "" : valor)}
        />
        <form
          className="flex min-w-0 flex-wrap items-end gap-2"
          onSubmit={(ev) => {
            ev.preventDefault();
            alCambiarCliente(textoCliente.trim());
          }}
        >
          <div className="flex min-w-0 flex-col gap-1">
            <label htmlFor={idCliente} className="text-cuerpo-chico font-semibold text-texto">
              Cliente
            </label>
            <input
              id={idCliente}
              name="cliente"
              type="text"
              value={textoCliente}
              onChange={(ev) => setTextoCliente(ev.target.value)}
              className="min-h-11 w-full min-w-0 rounded-campo border border-borde-control bg-control px-3 py-2 text-cuerpo text-texto wrap-break-word focus-visible:foco"
            />
          </div>
          <Boton type="submit" variante="borde">
            Filtrar por cliente
          </Boton>
        </form>
      </div>

      {datos.resumen ? (
        <p aria-live="polite" className="text-cuerpo-chico text-texto-2 tabular-nums">
          {datos.resumen.por_atender} por atender · {datos.resumen.atendidas} atendidas
        </p>
      ) : null}

      {dialogo === null ? aviso : null}

      {datos.solicitudes.length === 0 ? (
        <Vacio
          accion={
            <Boton variante="borde" onClick={alVolver}>
              Volver
            </Boton>
          }
        >
          No hay solicitudes en esta vista.
        </Vacio>
      ) : (
        <ul className="flex min-w-0 flex-col gap-3">
          {datos.solicitudes.map((solicitud) => {
            const estado = ESTADOS[solicitud.estado] ?? {
              texto: legible(solicitud.estado),
              tono: "neutro" as TonoChip,
              icono: Hourglass,
            };
            const campos = Object.keys(solicitud.campos_solicitados ?? {});
            const porAtender = esPorAtender(solicitud);
            return (
              <li key={solicitud.id} className="min-w-0">
                <Tarjeta className="min-w-0 wrap-break-word">
                  <div className="flex min-w-0 flex-wrap items-center gap-2">
                    <span className="min-w-0 font-semibold wrap-break-word">
                      {solicitud.folio ?? "Sin folio"}
                    </span>
                    <ChipEstado tono={estado.tono} icono={estado.icono}>
                      {estado.texto}
                    </ChipEstado>
                    {solicitud.tiene_conflicto ? (
                      <span className="text-cuerpo-chico font-medium text-retraso wrap-break-word">
                        Conflicto: un valor cambió desde la solicitud
                      </span>
                    ) : null}
                  </div>
                  <p className="mt-1 min-w-0 text-cuerpo-chico text-texto-2 wrap-break-word">
                    {solicitud.tramo_numero !== null
                      ? `Tramo ${solicitud.tramo_numero}`
                      : "Despacho"}
                    {solicitud.cliente ? ` · ${solicitud.cliente}` : ""}
                    {solicitud.unidad ? ` · Unidad ${solicitud.unidad}` : ""}
                    {solicitud.solicitado_por ? ` · Solicita ${solicitud.solicitado_por}` : ""}
                  </p>
                  <p className="min-w-0 wrap-break-word">{solicitud.motivo}</p>
                  <p className="min-w-0 text-cuerpo-chico text-texto-tenue tabular-nums wrap-break-word">
                    <time dateTime={solicitud.created_at}>
                      {formatearFechaHora(solicitud.created_at)}
                    </time>
                  </p>

                  <div className="mt-3 flex min-w-0 flex-col gap-1 overflow-x-auto">
                    <p className="grid min-w-0 grid-cols-4 gap-2 text-cuerpo-chico font-semibold text-texto-2">
                      <span>Campo</span>
                      <span>Solicitado</span>
                      <span>Original</span>
                      <span>Vigente</span>
                    </p>
                    {campos.map((campo) => (
                      <p
                        key={campo}
                        className="grid min-w-0 grid-cols-4 gap-2 text-cuerpo-chico wrap-break-word"
                      >
                        <span className="font-medium">{legible(campo)}</span>
                        <span className="min-w-0 tabular-nums wrap-break-word">
                          {textoValor(solicitud.campos_solicitados[campo])}
                        </span>
                        <span className="min-w-0 tabular-nums wrap-break-word">
                          {textoValor(solicitud.valores_actuales?.[campo])}
                        </span>
                        <span className="min-w-0 tabular-nums wrap-break-word">
                          {textoVigente(solicitud, campo)}
                        </span>
                      </p>
                    ))}
                  </div>

                  {solicitud.comentario_admin ? (
                    <p className="mt-2 min-w-0 text-cuerpo-chico text-texto-2 wrap-break-word">
                      Comentario: {solicitud.comentario_admin}
                    </p>
                  ) : null}

                  {porAtender ? (
                    <div className="mt-3 flex min-w-0 flex-wrap gap-2">
                      {solicitud.estado === "pendiente" ? (
                        <Boton
                          variante="borde"
                          disabled={deshabilitado}
                          onClick={(e) => abrir(e, solicitud, "revisar")}
                        >
                          Revisar
                        </Boton>
                      ) : null}
                      <Boton
                        variante="texto"
                        disabled={deshabilitado}
                        onClick={(e) => abrir(e, solicitud, "rechazar")}
                      >
                        Rechazar
                      </Boton>
                      <Boton
                        variante="principal"
                        disabled={deshabilitado || Boolean(solicitud.tiene_conflicto)}
                        onClick={(e) => abrir(e, solicitud, "aplicar")}
                      >
                        Aplicar
                      </Boton>
                    </div>
                  ) : null}
                </Tarjeta>
              </li>
            );
          })}
        </ul>
      )}

      {totalPaginas > 1 ? (
        <nav
          aria-label="Paginación de solicitudes"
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
        titulo={dialogo ? TEXTOS_DIALOGO[dialogo.tipo].titulo : "Solicitud de edición"}
        abierto={dialogo !== null}
        alCambiar={cerrar}
        devolverFoco={disparador}
      >
        <form onSubmit={alEnviar} className="flex min-w-0 flex-col gap-4" noValidate>
          {aviso}
          <p className="min-w-0 text-cuerpo-chico text-texto-2 wrap-break-word">
            {dialogo ? TEXTOS_DIALOGO[dialogo.tipo].ayuda : null}
          </p>
          <div className="flex min-w-0 flex-col gap-1">
            <label htmlFor={idComentario} className="font-semibold text-texto">
              Comentario
            </label>
            <textarea
              id={idComentario}
              name="comentario"
              value={comentario}
              disabled={deshabilitado}
              aria-invalid={errorComentario ? true : undefined}
              onChange={(ev) => {
                setComentario(ev.target.value);
                if (errorComentario) setErrorComentario(undefined);
              }}
              className="min-h-24 w-full min-w-0 rounded-campo border border-borde-control bg-control px-3 py-2 text-cuerpo text-texto wrap-break-word focus-visible:foco"
            />
            {errorComentario ? (
              <p className="min-w-0 text-cuerpo-chico text-retraso wrap-break-word">
                {errorComentario}
              </p>
            ) : null}
          </div>
          <div className="flex flex-wrap justify-end gap-2">
            <Boton variante="texto" disabled={deshabilitado} onClick={() => cerrar(false)}>
              Cancelar
            </Boton>
            <Boton
              type="submit"
              variante={dialogo?.tipo === "rechazar" ? "destructivo" : "principal"}
              cargando={guardando}
              disabled={deshabilitado && !guardando}
            >
              {dialogo ? TEXTOS_DIALOGO[dialogo.tipo].confirmar : "Confirmar"}
            </Boton>
          </div>
        </form>
      </Dialogo>
    </div>
  );
}
