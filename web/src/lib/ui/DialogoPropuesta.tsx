// Diálogo de una acción propuesta del motor (motor-reglas, R21): miga,
// comparativa y datos según el tipo, edición de parámetros, aprobar y
// descartar con el error junto a donde ocurrió (R24). Sin rutas, kilómetros
// ni ventanas de entrega (product §9).
import { useEffect, useRef, useState, type RefObject } from "react";

import { type Accion, useAprobarAccion, useDescartarAccion, useEditarAccion } from "../api/reglas";
import type { ClienteApi } from "../auth/api";
import { ErrorDeApi } from "../api/cliente";
import { Aviso } from "./Aviso";
import { Boton } from "./Boton";
import { Campo } from "./Campo";
import { Casilla } from "./Casilla";
import { Dialogo } from "./Dialogo";
import { EnlaceBoton } from "./EnlaceBoton";
import { useConfirmacion } from "./Toast";

export const GEOS_DEL_MONITOREO = ["GEO-01", "GEO-02", "GEO-03", "GEO-04", "GEO-05", "GEO-06"];

export function tituloDeAccion(accion: Accion): string {
  const parametros = accion.parametros as Record<string, unknown>;
  switch (accion.tipo) {
    case "abrir_incidencia":
      return typeof parametros.tipo === "string" && parametros.tipo
        ? parametros.tipo
        : "Abrir incidencia";
    case "avisar_cliente":
      return "Avisar al cliente";
    case "reasignar_monitorista":
      return "Reasignar monitorista";
    default:
      return typeof parametros.texto === "string" && parametros.texto ? parametros.texto : "Tarea";
  }
}

/** El dato corto que acompaña a la fila en el panel y en Despacho. */
export function datoDeAccion(accion: Accion): string {
  const parametros = accion.parametros as Record<string, unknown>;
  switch (accion.tipo) {
    case "abrir_incidencia":
      return typeof parametros.severidad === "string" ? parametros.severidad : "media";
    case "reasignar_monitorista":
      return `${String(parametros.de ?? "")} → ${String(parametros.a ?? "")}`;
    case "avisar_cliente":
      return parametros.incluir_detalle === false ? "Sin detalle" : "Con detalle";
    default:
      return "Pendiente";
  }
}

function explicacionDe(accion: Accion): string {
  const parametros = accion.parametros as Record<string, unknown>;
  switch (accion.tipo) {
    case "abrir_incidencia":
      return `Se propone abrir una incidencia (${String(parametros.severidad ?? "media")}) en este viaje. Al aprobarla queda registrada en la bitácora del tramo.`;
    case "avisar_cliente":
      return "Se propone publicar este aviso en la conversación del viaje. Puedes editar el texto antes de aprobarlo.";
    case "reasignar_monitorista":
      return `El ${String(parametros.de ?? "")} trae más tramos activos de los que puede atender. Se propone pasar los tramos elegibles al ${String(parametros.a ?? "")}.`;
    default:
      return "Se propone esta tarea para el centro de monitoreo. Al aprobarla queda aceptada en la bitácora.";
  }
}

function mensajeDe(error: unknown): string {
  return error instanceof ErrorDeApi
    ? error.message
    : "No se pudo completar la decisión. Revisa tu conexión e inténtalo de nuevo.";
}

export interface PropsDeDialogoPropuesta {
  api: ClienteApi;
  accion: Accion | null;
  abierto: boolean;
  alCambiar: (abierto: boolean) => void;
  devolverFoco: RefObject<HTMLElement | null>;
}

export function DialogoPropuesta({
  api,
  accion,
  abierto,
  alCambiar,
  devolverFoco,
}: PropsDeDialogoPropuesta) {
  const confirmar = useConfirmacion();
  const aprobar = useAprobarAccion(api);
  const editar = useEditarAccion(api);
  const descartar = useDescartarAccion(api);

  const [actual, setActual] = useState<Accion | null>(null);
  const [editando, setEditando] = useState(false);
  const [mensaje, setMensaje] = useState("");
  const [incluirDetalle, setIncluirDetalle] = useState(true);
  const [severidad, setSeveridad] = useState("media");
  const [notas, setNotas] = useState("");
  const [destino, setDestino] = useState("");
  const [textoTarea, setTextoTarea] = useState("");
  const [motivo, setMotivo] = useState("");
  const [errorCampo, setErrorCampo] = useState<string | null>(null);
  const [errorAccion, setErrorAccion] = useState<string | null>(null);
  const reintentarRef = useRef<(() => void) | null>(null);

  // Al abrir (o cambiar de acción) se siembran los campos desde la propuesta.
  useEffect(() => {
    if (!abierto || !accion) return;
    const parametros = accion.parametros as Record<string, unknown>;
    setActual(accion);
    setEditando(false);
    setErrorCampo(null);
    setErrorAccion(null);
    reintentarRef.current = null;
    setMotivo("");
    setMensaje(typeof parametros.mensaje === "string" ? parametros.mensaje : "");
    setIncluirDetalle(parametros.incluir_detalle !== false);
    setSeveridad(typeof parametros.severidad === "string" ? parametros.severidad : "media");
    setNotas(typeof parametros.notas === "string" ? parametros.notas : "");
    setDestino(typeof parametros.a === "string" ? parametros.a : "");
    setTextoTarea(typeof parametros.texto === "string" ? parametros.texto : "");
    // Solo al abrir o al cambiar de acción: la edición no se resiembra.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [abierto, accion?.id]);

  if (!accion || !actual) return null;
  const parametros = actual.parametros as Record<string, unknown>;
  const ocupado = aprobar.isPending || editar.isPending || descartar.isPending;

  function parametrosEditados(): Record<string, unknown> | null {
    switch (actual!.tipo) {
      case "avisar_cliente": {
        const texto = mensaje.trim();
        if (!texto) {
          setErrorCampo("Escribe el mensaje para el cliente.");
          return null;
        }
        if (Array.from(texto).length > 2000) {
          setErrorCampo("El mensaje puede tener hasta 2000 caracteres.");
          return null;
        }
        return { mensaje: texto, incluir_detalle: incluirDetalle };
      }
      case "abrir_incidencia": {
        if (!["alta", "media", "baja"].includes(severidad)) {
          setErrorCampo("Elige una severidad válida.");
          return null;
        }
        return { ...parametros, severidad, notas: notas.trim() };
      }
      case "reasignar_monitorista": {
        if (!GEOS_DEL_MONITOREO.includes(destino)) {
          setErrorCampo("Elige un GEO destino válido.");
          return null;
        }
        if (destino === parametros.de) {
          setErrorCampo("El GEO destino debe ser distinto del actual.");
          return null;
        }
        return { ...parametros, a: destino };
      }
      default: {
        const texto = textoTarea.trim();
        if (!texto) {
          setErrorCampo("Escribe la tarea.");
          return null;
        }
        if (Array.from(texto).length > 500) {
          setErrorCampo("La tarea puede tener hasta 500 caracteres.");
          return null;
        }
        return { texto };
      }
    }
  }

  async function guardarEdicion(): Promise<Accion | null> {
    if (!actual) return null;
    const parametrosNuevos = parametrosEditados();
    if (!parametrosNuevos) return null;
    setErrorCampo(null);
    try {
      const guardada = await editar.mutateAsync({
        id: actual.id,
        version: actual.version,
        parametros: parametrosNuevos,
      });
      setActual(guardada);
      setEditando(false);
      return guardada;
    } catch (error) {
      setErrorAccion(mensajeDe(error));
      reintentarRef.current = () => void guardarEdicion();
      return null;
    }
  }

  async function alAprobar() {
    setErrorAccion(null);
    let vigente = actual!;
    if (editando) {
      const guardada = await guardarEdicion();
      if (!guardada) return;
      vigente = guardada;
    }
    try {
      await aprobar.mutateAsync({ id: vigente.id });
      confirmar?.("Propuesta aprobada · registrada en la bitácora.");
      alCambiar(false);
    } catch (error) {
      setErrorAccion(mensajeDe(error));
      reintentarRef.current = () => void alAprobar();
    }
  }

  async function alDescartar() {
    if (motivo.trim() && Array.from(motivo.trim()).length > 500) {
      setErrorCampo("El motivo puede tener hasta 500 caracteres.");
      return;
    }
    setErrorAccion(null);
    try {
      await descartar.mutateAsync({
        id: actual!.id,
        version: actual!.version,
        motivo: motivo.trim() || undefined,
      });
      confirmar?.("Propuesta descartada · registrada en la bitácora.");
      alCambiar(false);
    } catch (error) {
      setErrorAccion(mensajeDe(error));
      reintentarRef.current = () => void alDescartar();
    }
  }

  return (
    <Dialogo
      titulo={tituloDeAccion(actual)}
      abierto={abierto}
      alCambiar={alCambiar}
      devolverFoco={devolverFoco}
    >
      <div className="flex min-w-0 flex-col gap-4">
        <p className="text-etiqueta text-texto-tenue">
          MOTOR DE REGLAS · {actual.folio ?? "Sin folio"} · {actual.regla}
        </p>
        <p className="text-cuerpo text-texto-2">{explicacionDe(actual)}</p>

        <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-cuerpo-chico">
          <dt className="text-texto-tenue">Estado</dt>
          <dd>{actual.estado === "pendiente" ? "Por aprobar" : actual.estado}</dd>
          <dt className="text-texto-tenue">Dato</dt>
          <dd className="wrap-break-word">{datoDeAccion(actual)}</dd>
          {actual.tipo === "avisar_cliente" && (
            <>
              <dt className="text-texto-tenue">Borrador</dt>
              <dd className="wrap-break-word">{String(parametros.mensaje ?? "")}</dd>
            </>
          )}
          {actual.tipo === "abrir_incidencia" && (
            <>
              <dt className="text-texto-tenue">Tipo</dt>
              <dd>{String(parametros.tipo ?? "Salida de carga tardía")}</dd>
              <dt className="text-texto-tenue">Notas</dt>
              <dd className="wrap-break-word">{String(parametros.notas ?? "—")}</dd>
            </>
          )}
          {actual.tipo === "reasignar_monitorista" && (
            <>
              <dt className="text-texto-tenue">Tramos elegibles</dt>
              <dd className="tabular-nums">
                {(parametros.tramo_ids as unknown[] | undefined)?.length ?? 0}
              </dd>
            </>
          )}
        </dl>

        {editando ? (
          <div className="flex min-w-0 flex-col gap-3">
            {actual.tipo === "avisar_cliente" && (
              <>
                <Campo
                  tipo="multilinea"
                  etiqueta="Mensaje para el cliente"
                  name="mensaje"
                  value={mensaje}
                  rows={4}
                  maxLength={2000}
                  error={errorCampo ?? undefined}
                  onChange={(evento) => setMensaje(evento.currentTarget.value)}
                />
                <Casilla
                  etiqueta="Incluir el detalle de los hitos"
                  marcada={incluirDetalle}
                  alCambiar={setIncluirDetalle}
                />
              </>
            )}
            {actual.tipo === "abrir_incidencia" && (
              <>
                <Campo
                  tipo="seleccion"
                  etiqueta="Severidad"
                  name="severidad"
                  value={severidad}
                  error={errorCampo ?? undefined}
                  onChange={(evento) => setSeveridad(evento.currentTarget.value)}
                >
                  <option value="alta">Alta</option>
                  <option value="media">Media</option>
                  <option value="baja">Baja</option>
                </Campo>
                <Campo
                  tipo="multilinea"
                  etiqueta="Notas"
                  name="notas"
                  value={notas}
                  rows={3}
                  onChange={(evento) => setNotas(evento.currentTarget.value)}
                />
              </>
            )}
            {actual.tipo === "reasignar_monitorista" && (
              <Campo
                tipo="seleccion"
                etiqueta="GEO destino"
                name="destino"
                value={destino}
                error={errorCampo ?? undefined}
                onChange={(evento) => setDestino(evento.currentTarget.value)}
              >
                {GEOS_DEL_MONITOREO.map((geo) => (
                  <option key={geo} value={geo}>
                    {geo}
                  </option>
                ))}
              </Campo>
            )}
            {actual.tipo === "tarea" && (
              <Campo
                tipo="texto"
                etiqueta="Tarea"
                name="texto"
                value={textoTarea}
                maxLength={500}
                error={errorCampo ?? undefined}
                onChange={(evento) => setTextoTarea(evento.currentTarget.value)}
              />
            )}
          </div>
        ) : null}

        <Campo
          tipo="multilinea"
          etiqueta="Motivo del descarte (opcional)"
          name="motivo"
          value={motivo}
          rows={2}
          maxLength={500}
          error={editando ? undefined : (errorCampo ?? undefined)}
          onChange={(evento) => setMotivo(evento.currentTarget.value)}
        />

        <Aviso tono="info">La decisión quedará guardada en la bitácora.</Aviso>

        {errorAccion ? (
          <Aviso
            tono="error"
            acciones={
              reintentarRef.current ? (
                <Boton variante="borde" onClick={() => reintentarRef.current?.()}>
                  Reintentar
                </Boton>
              ) : undefined
            }
          >
            {errorAccion}
          </Aviso>
        ) : null}

        <div className="flex flex-wrap items-center gap-2">
          <Boton
            variante="enlace"
            disabled={ocupado}
            onClick={() => {
              setErrorCampo(null);
              setEditando((v) => !v);
            }}
          >
            {editando ? "Cancelar edición" : "Editar"}
          </Boton>
          <span className="flex-1" />
          <Boton
            variante="destructivo"
            disabled={ocupado}
            cargando={descartar.isPending}
            onClick={() => void alDescartar()}
          >
            Descartar
          </Boton>
          {actual.viaje_id ? (
            <EnlaceBoton variante="borde" to={"/viajes/" + actual.viaje_id}>
              Ver viaje
            </EnlaceBoton>
          ) : null}
          {editando ? (
            <Boton
              variante="borde"
              disabled={ocupado}
              cargando={editar.isPending}
              onClick={() => void guardarEdicion()}
            >
              Guardar edición
            </Boton>
          ) : null}
          <Boton
            variante="negro"
            disabled={ocupado}
            cargando={aprobar.isPending}
            onClick={() => void alAprobar()}
          >
            Aprobar
          </Boton>
        </div>
      </div>
    </Dialogo>
  );
}
