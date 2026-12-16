// Mis solicitudes del cliente (migracion-escritura-monitoreo, R25-R26 y
// R33): historial de las solicitudes de edición propias —folio, tramo,
// cliente, unidad, estado, motivo, lo pedido contra lo original (y lo
// aplicado si ya se resolvió), la respuesta y las fechas, sin ids internos
// ni campos de administración— y, solo para `cliente_editor`, la sección
// para elegir un despacho propio y proponer un cambio: el diálogo trae los
// campos solicitables del despacho con su valor actual y al enviar solo
// viajan el motivo y los campos modificados. El aviso de la operación va
// dentro del diálogo abierto y fuera de él al cerrarlo.
import { Ban, CircleCheck, CircleX, Eye, Hourglass, type LucideIcon } from "lucide-react";
import { useId, useRef, useState, type FormEvent, type ReactNode } from "react";

import { formatearFechaHora } from "../dominio/fechas";
import type { components } from "../api/tipos";
import { cn } from "../utils";
import { Aviso } from "./Aviso";
import { Boton } from "./Boton";
import { Campo } from "./Campo";
import type { TonoChip } from "./ChipEstado";
import { ChipEstado } from "./ChipEstado";
import { Dialogo } from "./Dialogo";
import type { SolicitudEdicion } from "./RevisarSolicitudes";
import { Tarjeta } from "./Tarjeta";
import { Vacio } from "./Vacio";

/** La respuesta del cliente trae solo estos campos (R33: sin ids internos). */
export type SolicitudPropia = Pick<
  SolicitudEdicion,
  | "id"
  | "estado"
  | "folio"
  | "tramo_numero"
  | "cliente"
  | "unidad"
  | "motivo"
  | "campos_solicitados"
  | "valores_actuales"
  | "valores_aplicados"
  | "comentario_admin"
  | "created_at"
  | "reviewed_at"
  | "applied_at"
>;

/** Un despacho de `GET /api/v2/despachos` con lo que el editor necesita para proponer (R25). */
export type DespachoSolicitable = components["schemas"]["Despacho"] & {
  version: string;
  puede_solicitar_edicion: boolean;
  motivo_no_disponible: string | null;
  campos_solicitables: string[];
};

export interface PropsDeMisSolicitudes {
  solicitudes: SolicitudPropia[];
  /** Aviso de la operación (error/éxito): dentro del diálogo si está abierto. */
  aviso: ReactNode;
  /** Incluye «guardando» cuando viene de `useOperacion`: bloquea las acciones. */
  deshabilitado: boolean;
  /** Envío en curso: el botón de envío lo muestra en espera sin perder el foco (R36). */
  guardando: boolean;
  esEditor: boolean;
  despachos: DespachoSolicitable[] | undefined;
  errorDespachos: boolean;
  paginaDespachos: number;
  totalDespachos: number;
  limiteDespachos: number;
  alReintentarDespachos: () => void;
  alPaginarDespachos: (pagina: number) => void;
  alProponer: (
    despacho: DespachoSolicitable,
    motivo: string,
    cambios: Record<string, unknown>,
  ) => Promise<boolean>;
  alVolver: () => void;
}

const ESTADOS: Record<string, { texto: string; tono: TonoChip; icono: LucideIcon }> = {
  pendiente: { texto: "Pendiente", tono: "retraso", icono: Hourglass },
  en_revision: { texto: "En revisión", tono: "programado", icono: Eye },
  aplicada: { texto: "Aplicada", tono: "ok", icono: CircleCheck },
  rechazada: { texto: "Rechazada", tono: "riesgo", icono: CircleX },
  cancelada: { texto: "Cancelada", tono: "neutro", icono: Ban },
};

const CAMPOS_FECHA = [
  "salida_patio_programada",
  "cita_carga",
  "salida_carga_programada",
  "descarga_programada",
] as const;

const ETIQUETAS: Record<string, string> = {
  folio: "Folio",
  ruta: "Ruta",
  origen: "Origen",
  lugar_carga: "Lugar de carga",
  destino: "Destino",
  instrucciones: "Instrucciones",
  salida_patio_programada: "Salida de patio",
  cita_carga: "Cita de carga",
  salida_carga_programada: "Salida de carga",
  descarga_programada: "Descarga programada",
};

function legible(clave: string): string {
  const texto = clave.replace(/_/g, " ");
  return texto.charAt(0).toUpperCase() + texto.slice(1);
}

function etiquetaDe(campo: string): string {
  return ETIQUETAS[campo] ?? legible(campo);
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

function valorActual(despacho: DespachoSolicitable, campo: string): string | null {
  const valor = (despacho as unknown as Record<string, unknown>)[campo];
  return typeof valor === "string" ? valor : null;
}

interface FechaYHora {
  fecha: string;
  hora: string;
}

function partir(valor: string | null): FechaYHora {
  return { fecha: valor?.slice(0, 10) ?? "", hora: valor?.slice(11, 16) ?? "" };
}

function combinar({ fecha, hora }: FechaYHora): string | null {
  if (!fecha && !hora) return null;
  return `${fecha}T${hora.length === 5 ? `${hora}:00` : hora}-06:00`;
}

export function MisSolicitudes({
  solicitudes,
  aviso,
  deshabilitado,
  guardando,
  esEditor,
  despachos,
  errorDespachos,
  paginaDespachos,
  totalDespachos,
  limiteDespachos,
  alReintentarDespachos,
  alPaginarDespachos,
  alProponer,
  alVolver,
}: PropsDeMisSolicitudes) {
  const disparador = useRef<HTMLButtonElement>(null);
  const idInstrucciones = useId();
  const [despachoId, setDespachoId] = useState("");
  const [abierto, setAbierto] = useState(false);
  const [motivo, setMotivo] = useState("");
  const [errorMotivo, setErrorMotivo] = useState<string | undefined>(undefined);
  const [errorFormulario, setErrorFormulario] = useState<string | undefined>(undefined);
  const [textos, setTextos] = useState<Record<string, string>>({});
  const [fechas, setFechas] = useState<Record<string, FechaYHora>>({});
  // Línea base del borrador (R37): lo que el despacho traía al abrir el
  // formulario. Los cambios se calculan contra ella, no contra la última
  // consulta, para no reenviar valores que el usuario nunca tocó.
  const [baseTextos, setBaseTextos] = useState<Record<string, string>>({});
  const [baseFechas, setBaseFechas] = useState<Record<string, FechaYHora>>({});
  const [baseDe, setBaseDe] = useState<{ id: number; version: string } | null>(null);

  const seleccionado = (despachos ?? []).find((d) => String(d.id) === despachoId);

  // Si la consulta trae otra versión del mismo despacho (p. ej. tras el
  // «Actualizar» de un 409), se reubica la línea base: lo no tocado adopta
  // el valor nuevo y lo editado conserva la intención del usuario.
  if (
    seleccionado &&
    baseDe !== null &&
    baseDe.id === seleccionado.id &&
    baseDe.version !== seleccionado.version
  ) {
    const nuevosTextos = { ...textos };
    const nuevasBaseTextos = { ...baseTextos };
    const nuevasFechas = { ...fechas };
    const nuevasBaseFechas = { ...baseFechas };
    for (const campo of seleccionado.campos_solicitables) {
      if ((CAMPOS_FECHA as readonly string[]).includes(campo)) {
        const servidor = partir(valorActual(seleccionado, campo));
        const borrador = fechas[campo] ?? { fecha: "", hora: "" };
        const base = baseFechas[campo] ?? { fecha: "", hora: "" };
        if (borrador.fecha === base.fecha && borrador.hora === base.hora) {
          nuevasFechas[campo] = servidor;
        }
        nuevasBaseFechas[campo] = servidor;
      } else {
        const servidor = valorActual(seleccionado, campo) ?? "";
        if ((textos[campo] ?? "") === (baseTextos[campo] ?? "")) {
          nuevosTextos[campo] = servidor;
        }
        nuevasBaseTextos[campo] = servidor;
      }
    }
    setTextos(nuevosTextos);
    setBaseTextos(nuevasBaseTextos);
    setFechas(nuevasFechas);
    setBaseFechas(nuevasBaseFechas);
    setBaseDe({ id: seleccionado.id, version: seleccionado.version });
  }

  const totalPaginasDespachos =
    limiteDespachos > 0 ? Math.max(1, Math.ceil(totalDespachos / limiteDespachos)) : 1;
  const paginaActualDespachos = Math.min(Math.max(1, paginaDespachos), totalPaginasDespachos);

  const inicializarFormulario = (despacho: DespachoSolicitable) => {
    const textosIniciales: Record<string, string> = {};
    const fechasIniciales: Record<string, FechaYHora> = {};
    for (const campo of despacho.campos_solicitables) {
      if ((CAMPOS_FECHA as readonly string[]).includes(campo)) {
        fechasIniciales[campo] = partir(valorActual(despacho, campo));
      } else {
        textosIniciales[campo] = valorActual(despacho, campo) ?? "";
      }
    }
    setTextos(textosIniciales);
    setFechas(fechasIniciales);
    setBaseTextos(textosIniciales);
    setBaseFechas(fechasIniciales);
    setBaseDe({ id: despacho.id, version: despacho.version });
    setMotivo("");
    setErrorMotivo(undefined);
    setErrorFormulario(undefined);
  };

  const elegirDespacho = (id: string) => {
    setDespachoId(id);
    const despacho = (despachos ?? []).find((d) => String(d.id) === id);
    if (despacho) inicializarFormulario(despacho);
  };

  const cerrar = (siguiente: boolean) => {
    setAbierto(siguiente);
    if (!siguiente && seleccionado) inicializarFormulario(seleccionado);
  };

  const alEnviar = async (evento: FormEvent) => {
    evento.preventDefault();
    if (!seleccionado || !seleccionado.puede_solicitar_edicion || deshabilitado) return;

    const motivoLimpio = motivo.trim();
    if (motivoLimpio.length < 5 || motivoLimpio.length > 500) {
      setErrorMotivo("Escribe un motivo de 5 a 500 caracteres.");
      return;
    }
    setErrorMotivo(undefined);

    if (seleccionado.campos_solicitables.includes("folio") && !(textos.folio ?? "").trim()) {
      setErrorFormulario("El folio no puede quedar vacío.");
      return;
    }

    const cambios: Record<string, unknown> = {};
    for (const campo of seleccionado.campos_solicitables) {
      if ((CAMPOS_FECHA as readonly string[]).includes(campo)) {
        const valor = fechas[campo] ?? { fecha: "", hora: "" };
        if (Boolean(valor.fecha) !== Boolean(valor.hora)) {
          setErrorFormulario("Completa la fecha y la hora de los horarios que cambies.");
          return;
        }
        const combinado = combinar(valor);
        const baseNormalizada = combinar(baseFechas[campo] ?? { fecha: "", hora: "" });
        if (combinado !== baseNormalizada) cambios[campo] = combinado;
      } else {
        const nuevo = (textos[campo] ?? "").trim();
        const base = (baseTextos[campo] ?? "").trim();
        if (nuevo !== base) {
          if (nuevo) {
            cambios[campo] = nuevo;
          } else if (campo === "lugar_carga" || campo === "instrucciones") {
            cambios[campo] = null;
          }
        }
      }
    }
    if (Object.keys(cambios).length === 0) {
      setErrorFormulario("Modifica al menos un campo para pedir el cambio.");
      return;
    }
    setErrorFormulario(undefined);

    const confirmada = await alProponer(seleccionado, motivoLimpio, cambios);
    if (confirmada) cerrar(false);
  };

  return (
    <div className="flex min-w-0 flex-col gap-4">
      {abierto ? null : aviso}

      {esEditor ? (
        <Tarjeta
          tono="hoja"
          como="section"
          aria-label="Solicitar un cambio"
          className="wrap-break-word"
        >
          <div className="flex min-w-0 flex-col gap-3">
            <h2 className="text-seccion text-texto">Solicitar un cambio</h2>
            <p className="text-cuerpo-chico text-texto-2 wrap-break-word">
              Elige uno de tus despachos y propone los cambios. Tu solicitud quedará pendiente de
              revisión; no se aplica nada hasta que monitoreo la apruebe.
            </p>
            {errorDespachos ? (
              <>
                <Aviso tono="error">No se pudieron cargar tus despachos.</Aviso>
                <div>
                  <Boton variante="borde" onClick={alReintentarDespachos}>
                    Reintentar
                  </Boton>
                </div>
              </>
            ) : despachos === undefined ? (
              <p className="text-cuerpo-chico text-texto-2">Cargando tus despachos…</p>
            ) : (
              <>
                <Campo
                  tipo="seleccion"
                  etiqueta="Despacho"
                  value={despachoId}
                  disabled={deshabilitado}
                  onChange={(evento) => elegirDespacho(evento.target.value)}
                >
                  <option value="">Elige un despacho</option>
                  {despachos.map((despacho) => (
                    <option key={despacho.id} value={despacho.id}>
                      {`${despacho.folio} · Tramo ${despacho.tramo_numero} · ${despacho.economico}`}
                    </option>
                  ))}
                </Campo>
                {seleccionado && !seleccionado.puede_solicitar_edicion ? (
                  <Aviso tono="info">
                    {seleccionado.motivo_no_disponible ??
                      "Este despacho no permite solicitar un cambio."}
                  </Aviso>
                ) : null}
                <div>
                  <Boton
                    ref={disparador}
                    type="button"
                    variante="principal"
                    disabled={!seleccionado?.puede_solicitar_edicion || deshabilitado}
                    onClick={() => {
                      if (seleccionado) inicializarFormulario(seleccionado);
                      setAbierto(true);
                    }}
                  >
                    Proponer cambio
                  </Boton>
                </div>
                {totalPaginasDespachos > 1 ? (
                  <nav
                    aria-label="Paginación de despachos"
                    className="flex flex-wrap items-center justify-between gap-3"
                  >
                    <Boton
                      variante="borde"
                      disabled={deshabilitado || paginaActualDespachos <= 1}
                      onClick={() => alPaginarDespachos(paginaActualDespachos - 1)}
                    >
                      Anterior
                    </Boton>
                    <output
                      aria-live="polite"
                      className="text-cuerpo-chico text-texto-2 tabular-nums"
                    >
                      Página {paginaActualDespachos} de {totalPaginasDespachos}
                    </output>
                    <Boton
                      variante="borde"
                      disabled={deshabilitado || paginaActualDespachos >= totalPaginasDespachos}
                      onClick={() => alPaginarDespachos(paginaActualDespachos + 1)}
                    >
                      Siguiente
                    </Boton>
                  </nav>
                ) : null}
              </>
            )}
          </div>
        </Tarjeta>
      ) : null}

      <section aria-label="Mis solicitudes" className="flex min-w-0 flex-col gap-3">
        <h2 className="text-titulo-tarjeta text-texto">Historial de solicitudes</h2>
        {solicitudes.length === 0 ? (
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
            {solicitudes.map((solicitud) => {
              const estado = ESTADOS[solicitud.estado] ?? {
                texto: legible(solicitud.estado),
                tono: "neutro" as TonoChip,
                icono: Hourglass,
              };
              const campos = Object.keys(solicitud.campos_solicitados ?? {});
              const conAplicados = solicitud.valores_aplicados !== null;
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
                    </div>
                    <p className="mt-1 min-w-0 text-cuerpo-chico text-texto-2 wrap-break-word">
                      {solicitud.tramo_numero !== null
                        ? `Tramo ${solicitud.tramo_numero}`
                        : "Despacho"}
                      {solicitud.cliente ? ` · ${solicitud.cliente}` : ""}
                      {solicitud.unidad ? ` · Unidad ${solicitud.unidad}` : ""}
                    </p>
                    <p className="min-w-0 wrap-break-word">{solicitud.motivo}</p>
                    <p className="min-w-0 text-cuerpo-chico text-texto-tenue tabular-nums wrap-break-word">
                      <time dateTime={solicitud.created_at}>
                        {formatearFechaHora(solicitud.created_at)}
                      </time>
                      {solicitud.reviewed_at ? (
                        <>
                          {" · Revisada "}
                          <time dateTime={solicitud.reviewed_at}>
                            {formatearFechaHora(solicitud.reviewed_at)}
                          </time>
                        </>
                      ) : null}
                      {solicitud.applied_at ? (
                        <>
                          {" · Aplicada "}
                          <time dateTime={solicitud.applied_at}>
                            {formatearFechaHora(solicitud.applied_at)}
                          </time>
                        </>
                      ) : null}
                    </p>

                    <div className="mt-3 flex min-w-0 flex-col gap-1 overflow-x-auto">
                      <p
                        className={cn(
                          "grid min-w-0 gap-2 text-cuerpo-chico font-semibold text-texto-2",
                          conAplicados ? "grid-cols-4" : "grid-cols-3",
                        )}
                      >
                        <span>Campo</span>
                        <span>Solicitado</span>
                        <span>Original</span>
                        {conAplicados ? <span>Aplicado</span> : null}
                      </p>
                      {campos.map((campo) => (
                        <p
                          key={campo}
                          className={cn(
                            "grid min-w-0 gap-2 text-cuerpo-chico wrap-break-word",
                            conAplicados ? "grid-cols-4" : "grid-cols-3",
                          )}
                        >
                          <span className="font-medium">{etiquetaDe(campo)}</span>
                          <span className="min-w-0 tabular-nums wrap-break-word">
                            {textoValor(solicitud.campos_solicitados[campo])}
                          </span>
                          <span className="min-w-0 tabular-nums wrap-break-word">
                            {textoValor(solicitud.valores_actuales?.[campo])}
                          </span>
                          {conAplicados ? (
                            <span className="min-w-0 tabular-nums wrap-break-word">
                              {textoValor(solicitud.valores_aplicados?.[campo])}
                            </span>
                          ) : null}
                        </p>
                      ))}
                    </div>

                    {solicitud.comentario_admin ? (
                      <p className="mt-2 min-w-0 text-cuerpo-chico text-texto-2 wrap-break-word">
                        Respuesta: {solicitud.comentario_admin}
                      </p>
                    ) : null}
                  </Tarjeta>
                </li>
              );
            })}
          </ul>
        )}
      </section>

      <Dialogo
        titulo="Solicitar cambio de programación"
        abierto={abierto}
        alCambiar={cerrar}
        devolverFoco={disparador}
      >
        <form onSubmit={alEnviar} className="flex min-w-0 flex-col gap-4" noValidate>
          {seleccionado ? (
            <p className="min-w-0 text-cuerpo-chico text-texto-2 wrap-break-word">
              {seleccionado.folio} · Tramo {seleccionado.tramo_numero} · Unidad{" "}
              {seleccionado.economico}. Solo se envían los campos que cambies.
            </p>
          ) : null}
          {aviso}
          {errorFormulario ? <Aviso tono="error">{errorFormulario}</Aviso> : null}
          <Campo
            tipo="texto"
            etiqueta="Motivo"
            obligatorio
            ayuda="De 5 a 500 caracteres."
            maxLength={500}
            value={motivo}
            disabled={deshabilitado}
            {...(errorMotivo ? { error: errorMotivo } : {})}
            onChange={(evento) => {
              setMotivo(evento.target.value);
              if (errorMotivo) setErrorMotivo(undefined);
            }}
          />
          {(seleccionado?.campos_solicitables ?? []).map((campo) => {
            if ((CAMPOS_FECHA as readonly string[]).includes(campo)) {
              const valor = fechas[campo] ?? { fecha: "", hora: "" };
              return (
                <fieldset key={campo} className="flex min-w-0 flex-wrap items-end gap-2">
                  <legend className="mb-1 w-full text-cuerpo-chico font-medium text-texto">
                    {etiquetaDe(campo)}
                  </legend>
                  <Campo
                    tipo="fecha"
                    etiqueta={`${etiquetaDe(campo)} · fecha`}
                    value={valor.fecha}
                    disabled={deshabilitado}
                    onChange={(evento) =>
                      setFechas((previo) => ({
                        ...previo,
                        [campo]: { ...valor, fecha: evento.target.value },
                      }))
                    }
                  />
                  <Campo
                    tipo="hora"
                    etiqueta={`${etiquetaDe(campo)} · hora`}
                    value={valor.hora}
                    disabled={deshabilitado}
                    onChange={(evento) =>
                      setFechas((previo) => ({
                        ...previo,
                        [campo]: { ...valor, hora: evento.target.value },
                      }))
                    }
                  />
                </fieldset>
              );
            }
            if (campo === "instrucciones") {
              return (
                <div key={campo} className="flex min-w-0 flex-col gap-1">
                  <label htmlFor={idInstrucciones} className="font-semibold text-texto">
                    Instrucciones
                  </label>
                  <textarea
                    id={idInstrucciones}
                    name="instrucciones"
                    value={textos[campo] ?? ""}
                    disabled={deshabilitado}
                    maxLength={4000}
                    onChange={(evento) =>
                      setTextos((previo) => ({ ...previo, [campo]: evento.target.value }))
                    }
                    className={cn(
                      "min-h-24 w-full min-w-0 rounded-campo border border-borde-control bg-control px-3 py-2",
                      "text-cuerpo text-texto wrap-break-word focus-visible:foco",
                    )}
                  />
                </div>
              );
            }
            return (
              <Campo
                key={campo}
                tipo="texto"
                etiqueta={etiquetaDe(campo)}
                value={textos[campo] ?? ""}
                disabled={deshabilitado}
                onChange={(evento) =>
                  setTextos((previo) => ({ ...previo, [campo]: evento.target.value }))
                }
              />
            );
          })}
          <div className="flex flex-wrap justify-end gap-2">
            <Boton
              type="button"
              variante="texto"
              disabled={deshabilitado}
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
              Enviar solicitud
            </Boton>
          </div>
        </form>
      </Dialogo>
    </div>
  );
}
