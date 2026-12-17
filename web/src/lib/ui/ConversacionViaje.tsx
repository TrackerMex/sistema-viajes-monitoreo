// Conversación del viaje (migracion-mensajes-viaje, R10 y su parte de R13):
// lista de mensajes con su origen y formulario de envío. Los tipos son los
// del contrato generado (parte 1, `contrato-listo.md`). El área de texto es
// propia de esta feature (enmienda técnica:
// no se toca Campo.tsx) sobre el `Textarea` de shadcn ya tematizado.
//
// Identidad (cruce H1/H6): el componente exportado lee la sesión del
// contexto y monta la conversación interna con `key` de viaje + sesión, así
// que al cambiar de viaje o de cuenta la instancia anterior se desmonta
// entera (borrador, error, pendiente, clave y caché) y una respuesta tardía
// suya no puede tocar la vista nueva.
//
// Historial (segunda vuelta): los mensajes se acumulan por id en un solo
// conjunto ordenado; la página reciente del sondeo se fusiona con lo ya
// visto en vez de sustituirlo. Si entre sondeos llegaron más de una página,
// el hueco se rellena con `antes_de` hasta enlazar con lo conocido. La lista
// vive en un contenedor con desplazamiento propio: abre al final, sigue al
// final solo si la persona ya estaba ahí y conserva la lectura al agregar
// mensajes anteriores arriba.
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useContext, useEffect, useLayoutEffect, useRef, useState } from "react";

import { ErrorDeApi, type ClienteApi } from "../auth/api";
import { SesionActiva } from "../auth/estado";
import { useFase } from "../api/fase";
import { claveMensajes, marcarMensajeLeido } from "../api/notificaciones-mensajes";
import type { components } from "../api/tipos";
import { formatearFechaHora } from "../dominio/fechas";
import { Aviso } from "./Aviso";
import { Avatar } from "./Avatar";
import { Boton } from "./Boton";
import { Esqueleto } from "./Esqueleto";
import { Tarjeta } from "./Tarjeta";
import { useConfirmacion } from "./Toast";
import { Vacio } from "./Vacio";
import { Textarea } from "./shadcn/textarea";

/** Un mensaje tal como lo devuelve `GET /api/v2/viajes/{id}/mensajes` (R2). */
export type MensajeDeViaje = components["schemas"]["MensajeDeViaje"];

type RespuestaMensajes = components["schemas"]["ConversacionDeViaje"];

export interface PropsDeConversacion {
  api: ClienteApi;
  viajeId: number;
}

const MAXIMO = 2000;
/** Página que abre la conversación (el máximo que acepta R2). */
const LIMITE_PAGINA = 50;
/** Mismo sondeo que la campana de la 12 (`INTERVALO_SONDEO_MS`). */
const INTERVALO_SONDEO_MS = 30_000;

const ETIQUETAS_ORIGEN: Record<MensajeDeViaje["origen"], string> = {
  monitoreo: "Monitoreo",
  cliente: "Cliente",
  regla: "Aviso de monitoreo",
};

function claveNueva(): string {
  return crypto.randomUUID();
}

/** Orden cronológico de la conversación: `created_at ASC, id ASC`. */
function porOrden(a: MensajeDeViaje, b: MensajeDeViaje): number {
  if (a.created_at !== b.created_at) return a.created_at < b.created_at ? -1 : 1;
  return a.id - b.id;
}

/** Une dos listas por id (sin repetir) y las deja en orden cronológico. */
function fusionar(actuales: MensajeDeViaje[], nuevos: MensajeDeViaje[]): MensajeDeViaje[] {
  const mapa = new Map(actuales.map((m) => [m.id, m]));
  for (const m of nuevos) mapa.set(m.id, m);
  return [...mapa.values()].sort(porOrden);
}

export function ConversacionViaje({ api, viajeId }: PropsDeConversacion) {
  const idSesion = useContext(SesionActiva);
  return (
    <ConversacionInterna
      key={`${viajeId}:${idSesion ?? ""}`}
      api={api}
      viajeId={viajeId}
      idSesion={idSesion}
    />
  );
}

interface PropsInternas extends PropsDeConversacion {
  idSesion: string | null;
}

function ConversacionInterna({ api, viajeId, idSesion }: PropsInternas) {
  const confirmar = useConfirmacion();
  const queryClient = useQueryClient();
  const fase = useFase(api);
  const [texto, setTexto] = useState("");
  const [errorCampo, setErrorCampo] = useState<string | null>(null);
  const [fallo, setFallo] = useState<string | null>(null);
  const [enviando, setEnviando] = useState(false);
  // Tras un fallo sin respuesta clara, reintentar repite el mismo cuerpo con
  // la misma clave y los campos quedan bloqueados hasta resolverlo (14/15).
  const [pendiente, setPendiente] = useState<{ clave: string; cuerpo: string } | null>(null);
  // La clave pertenece a un cuerpo (H2): solo se conserva para reintentar el
  // mismo texto tras un resultado incierto; si el cuerpo cambia, hay clave nueva.
  const claveRef = useRef<{ clave: string; cuerpo: string } | null>(null);
  const controladorRef = useRef<AbortController | null>(null);
  const vivoRef = useRef(true);
  // Todo lo ya visto, acumulado por id: el sondeo fusiona, nunca sustituye.
  const conocidosRef = useRef<MensajeDeViaje[]>([]);
  const [conocidos, setConocidos] = useState<MensajeDeViaje[]>([]);
  const [hayAnterioresLejos, setHayAnterioresLejos] = useState<boolean | null>(null);
  const [cargandoAnteriores, setCargandoAnteriores] = useState(false);
  const [errorAnteriores, setErrorAnteriores] = useState(false);
  // Resumen para el único elemento vivo (H5): la lista no se lee entera.
  const [anuncio, setAnuncio] = useState("");
  const [sinLeer, setSinLeer] = useState(0);
  const vistosRef = useRef<Set<number>>(new Set());
  const primeraCargaRef = useRef(true);
  const anuncioTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  // Hueco entre lo conocido y la página reciente que aún no enlaza (p. ej.
  // porque rellenarlo falló): se recuerda y se reintenta en cada sondeo.
  const huecoRef = useRef<{ antesDe: number; enlazarConId: number } | null>(null);
  const rellenandoRef = useRef(false);
  // Desplazamiento propio de la lista (segunda vuelta, punto 2).
  const scrollRef = useRef<HTMLElement>(null);
  const alFinalRef = useRef(true);
  const aperturaRef = useRef(true);
  const ajustarArribaRef = useRef(false);
  const alturaPreviaRef = useRef(0);
  // Ancla de lectura al agregar anteriores: primer mensaje visible y su
  // posición respecto al contenedor, para restaurarla tras el agregado.
  const anclaRef = useRef<{ id: number; relativo: number } | null>(null);
  // R12: hasta dónde ya se pidió marcar leída esta conversación en esta
  // instancia. Solo se avanza con la lista al final (todo lo mostrado se
  // lee); si la marca falla se retrocede para reintentar en el sondeo.
  const ultimoMarcadoRef = useRef(0);

  useEffect(() => {
    vivoRef.current = true;
    return () => {
      vivoRef.current = false;
      controladorRef.current?.abort();
      if (anuncioTimerRef.current) clearTimeout(anuncioTimerRef.current);
    };
  }, []);

  // Vacía primero y repite el resumen en el siguiente turno: si el texto
  // llega repetido («1 mensaje nuevo» dos veces seguidas), el lector de
  // pantalla lo anuncia igual en cada llegada.
  function anunciar(texto: string) {
    if (anuncioTimerRef.current) clearTimeout(anuncioTimerRef.current);
    setAnuncio("");
    anuncioTimerRef.current = setTimeout(() => {
      if (vivoRef.current) setAnuncio(texto);
    }, 0);
  }

  const claveConsulta = ["viaje-mensajes", idSesion, viajeId] as const;
  const consulta = useQuery<RespuestaMensajes>({
    queryKey: claveConsulta,
    retry: false,
    refetchInterval: INTERVALO_SONDEO_MS,
    queryFn: async ({ signal }) => {
      const { data } = await api.GET("/api/v2/viajes/{id}/mensajes", {
        params: { path: { id: viajeId }, query: { limite: LIMITE_PAGINA } },
        signal,
      });
      if (!data) throw new Error("Respuesta de mensajes incompleta.");
      return data;
    },
  });

  function acumular(nuevos: MensajeDeViaje[]): MensajeDeViaje[] {
    const fusion = fusionar(conocidosRef.current, nuevos);
    conocidosRef.current = fusion;
    setConocidos(fusion);
    return fusion;
  }

  // R12: marca leída esta conversación solo hasta `elUltimoId` —el último
  // mensaje mostrado— y solo si se está al final de la lista. La respuesta
  // reemplaza la caché de la campana (misma clave con la sesión), así el
  // aviso desaparece sin esperar al sondeo. Si no se puede mostrar la
  // conversación, este código nunca corre y el aviso sigue.
  async function marcarVistosHasta(elUltimoId: number | undefined) {
    if (!elUltimoId || fase.soloLectura) return;
    if (elUltimoId <= ultimoMarcadoRef.current) return;
    const anterior = ultimoMarcadoRef.current;
    ultimoMarcadoRef.current = elUltimoId;
    try {
      const respuesta = await marcarMensajeLeido(api, viajeId, elUltimoId);
      if (!vivoRef.current) return;
      queryClient.setQueryData(claveMensajes(idSesion), respuesta);
    } catch {
      if (ultimoMarcadoRef.current === elUltimoId) ultimoMarcadoRef.current = anterior;
    }
  }

  // Si entre sondeos llegó más de una página, pide lo que falta con
  // `antes_de` hasta enlazar con el id más nuevo que ya se conocía. Si una
  // petición falla, el hueco queda recordado en `huecoRef` (con el cursor
  // ya alcanzado) y el siguiente sondeo lo reintenta desde ahí: la página
  // nueva ya entró en `conocidos`, así que sin recordarlo nunca se notaría.
  async function rellenarHueco() {
    const hueco = huecoRef.current;
    if (!hueco || rellenandoRef.current) return;
    rellenandoRef.current = true;
    const controlador = new AbortController();
    controladorRef.current = controlador;
    let cursor = hueco.antesDe;
    const enlazarConId = hueco.enlazarConId;
    try {
      while (vivoRef.current && !controlador.signal.aborted) {
        const { data: respuesta } = await api.GET("/api/v2/viajes/{id}/mensajes", {
          params: { path: { id: viajeId }, query: { limite: LIMITE_PAGINA, antes_de: cursor } },
          signal: controlador.signal,
        });
        if (!respuesta) throw new Error("Respuesta de mensajes incompleta.");
        if (!vivoRef.current || controlador.signal.aborted) return;
        if (respuesta.mensajes.length === 0) {
          huecoRef.current = null;
          return;
        }
        for (const m of respuesta.mensajes) vistosRef.current.add(m.id);
        acumular(respuesta.mensajes);
        // Enlazado: el lote ya se solapa con lo conocido (su mensaje más
        // antiguo no es posterior al más nuevo que ya se tenía), o se
        // llegó al principio sin más mensajes.
        if (
          respuesta.mensajes[0]!.id <= enlazarConId ||
          respuesta.mensajes.length < LIMITE_PAGINA
        ) {
          huecoRef.current = null;
          return;
        }
        cursor = respuesta.mensajes[0]!.id;
        huecoRef.current = { antesDe: cursor, enlazarConId };
      }
    } catch {
      huecoRef.current = { antesDe: cursor, enlazarConId };
      return;
    } finally {
      rellenandoRef.current = false;
      if (controladorRef.current === controlador) controladorRef.current = null;
    }
  }

  // Al llegar una página (primera carga o sondeo): anunciar solo lo nuevo,
  // acumularla por id y, si quedó un hueco, rellenarlo.
  const paginaActual = consulta.data?.mensajes ?? [];
  useEffect(() => {
    if (!consulta.data) return;
    const pagina = consulta.data.mensajes;
    const nuevos = pagina.filter((m) => !vistosRef.current.has(m.id));
    for (const m of pagina) vistosRef.current.add(m.id);
    if (!primeraCargaRef.current && nuevos.length > 0) {
      anunciar(
        `${nuevos.length} mensaje${nuevos.length === 1 ? "" : "s"} nuevo${nuevos.length === 1 ? "" : "s"}`,
      );
      if (!alFinalRef.current) setSinLeer((previos) => previos + nuevos.length);
    }
    primeraCargaRef.current = false;

    const antes = conocidosRef.current;
    const masNuevoConocido = antes.length > 0 ? antes[antes.length - 1]!.id : null;
    const fusion = acumular(pagina);
    if (masNuevoConocido !== null && pagina.length > 0 && pagina[0]!.id > masNuevoConocido + 1) {
      huecoRef.current = { antesDe: pagina[0]!.id, enlazarConId: masNuevoConocido };
    }
    if (huecoRef.current) void rellenarHueco();
    // R12: con la lista al final, todo lo acumulado quedó en pantalla (al
    // abrir se baja al final; si la persona subió a leer atrás, no se marca
    // lo nuevo hasta volver abajo). `fase.soloLectura` va en las
    // dependencias: al saberse la fase se marca lo ya mostrado.
    if (alFinalRef.current) void marcarVistosHasta(fusion.at(-1)?.id);
    // Se depende de `dataUpdatedAt`, no de `data`: un sondeo puede traer
    // exactamente lo mismo (TanStack conserva la referencia), pero el
    // reintento del hueco debe correr en cada sondeo aunque nada cambie.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [consulta.dataUpdatedAt, fase.soloLectura]);

  const mensajes = fusionar(conocidos, paginaActual);
  const ultimoId = mensajes[mensajes.length - 1]?.id;
  const hayConocidosLejanos =
    conocidos.length > 0 && paginaActual.length > 0 && conocidos[0]!.id < paginaActual[0]!.id;
  const hayAnteriores = hayConocidosLejanos
    ? (hayAnterioresLejos ?? consulta.data?.hay_anteriores ?? false)
    : (consulta.data?.hay_anteriores ?? false);
  const bloqueado = enviando || pendiente !== null;

  // Al abrir, al final. Al llegar mensajes, seguir al final solo si ya se
  // estaba ahí. Al agregar anteriores arriba, conservar lo que se lee.
  useLayoutEffect(() => {
    const el = scrollRef.current;
    if (!el || mensajes.length === 0) return;
    if (ajustarArribaRef.current) {
      const ancla = anclaRef.current;
      const nodo = ancla ? el.querySelector(`[data-mensaje-id="${ancla.id}"]`) : null;
      if (ancla && nodo) {
        const ahora = nodo.getBoundingClientRect().y - el.getBoundingClientRect().y;
        el.scrollTop += ahora - ancla.relativo;
      } else {
        el.scrollTop += Math.max(0, el.scrollHeight - alturaPreviaRef.current);
      }
      ajustarArribaRef.current = false;
      anclaRef.current = null;
      return;
    }
    if (aperturaRef.current) {
      el.scrollTop = el.scrollHeight;
      alFinalRef.current = true;
      aperturaRef.current = false;
    } else if (alFinalRef.current) {
      el.scrollTop = el.scrollHeight;
    }
  }, [mensajes.length, ultimoId]);

  function alDesplazarse() {
    const el = scrollRef.current;
    if (!el) return;
    const alFinal = el.scrollHeight - el.scrollTop - el.clientHeight < 8;
    alFinalRef.current = alFinal;
    if (alFinal) {
      setSinLeer(0);
      // R12: al volver al final se marca hasta el último mensaje mostrado.
      void marcarVistosHasta(ultimoId);
    }
  }

  function irAlFinal() {
    const el = scrollRef.current;
    if (!el) return;
    el.scrollTop = el.scrollHeight;
    alFinalRef.current = true;
    setSinLeer(0);
    void marcarVistosHasta(ultimoId);
  }

  function validar(valor: string): string | null {
    const recortado = valor.trim();
    if (recortado.length === 0) return "Escribe un mensaje.";
    if (recortado.length > MAXIMO) return "El mensaje puede tener hasta 2000 caracteres.";
    return null;
  }

  async function cargarAnteriores() {
    if (cargandoAnteriores || mensajes.length === 0) return;
    const controlador = new AbortController();
    controladorRef.current = controlador;
    const el = scrollRef.current;
    alturaPreviaRef.current = el ? el.scrollHeight : 0;
    const primeroId = mensajes[0]!.id;
    const nodoPrimero = el?.querySelector(`[data-mensaje-id="${primeroId}"]`);
    anclaRef.current =
      el && nodoPrimero
        ? {
            id: primeroId,
            relativo: nodoPrimero.getBoundingClientRect().y - el.getBoundingClientRect().y,
          }
        : null;
    setCargandoAnteriores(true);
    setErrorAnteriores(false);
    try {
      const antesDe = mensajes[0]!.id;
      const { data: respuesta } = await api.GET("/api/v2/viajes/{id}/mensajes", {
        params: { path: { id: viajeId }, query: { limite: LIMITE_PAGINA, antes_de: antesDe } },
        signal: controlador.signal,
      });
      if (!respuesta) throw new Error("Respuesta de mensajes incompleta.");
      if (!vivoRef.current || controlador.signal.aborted) return;
      for (const m of respuesta.mensajes) vistosRef.current.add(m.id);
      ajustarArribaRef.current = true;
      acumular(respuesta.mensajes);
      setHayAnterioresLejos(respuesta.hay_anteriores);
    } catch {
      if (!vivoRef.current || controlador.signal.aborted) return;
      setErrorAnteriores(true);
    } finally {
      if (vivoRef.current) setCargandoAnteriores(false);
      if (controladorRef.current === controlador) controladorRef.current = null;
    }
  }

  async function enviar(cuerpo: string, clave: string) {
    const controlador = new AbortController();
    controladorRef.current = controlador;
    setEnviando(true);
    setFallo(null);
    try {
      const { data: creado } = await api.POST("/api/v2/viajes/{id}/mensajes", {
        params: { path: { id: viajeId }, header: { "Idempotency-Key": clave } },
        body: { cuerpo },
        signal: controlador.signal,
      });
      if (!creado) throw new Error("Respuesta de mensaje incompleta.");
      // Si esta instancia ya no es la viva (cambió el viaje o la sesión), su
      // respuesta tardía no toca la vista nueva.
      if (!vivoRef.current || controlador.signal.aborted) return;
      if (typeof creado?.id === "number") vistosRef.current.add(creado.id);
      setTexto("");
      setErrorCampo(null);
      setPendiente(null);
      claveRef.current = null;
      confirmar?.("Mensaje enviado.");
      await queryClient.invalidateQueries({ queryKey: claveConsulta });
    } catch (error) {
      if (controlador.signal.aborted || !vivoRef.current) return;
      if (error instanceof ErrorDeApi && error.codigo === "solo_lectura") {
        // «Solo lectura» no confirma ni rechaza este envío: si era un
        // reintento incierto, el primero pudo haberse guardado y su clave
        // se conserva hasta una respuesta que sí lo confirme o lo rechace
        // (si cambia el cuerpo, alEnviar crea otra clave).
        setFallo(error.message);
      } else if (error instanceof ErrorDeApi && (error.estado === 0 || error.estado >= 500)) {
        // Sin respuesta clara: el envío pudo confirmarse. Se bloquea el
        // texto y reintentar repite cuerpo y clave exactos.
        setPendiente({ clave, cuerpo });
        setFallo("No se pudo enviar el mensaje. Tu conexión parece interrumpida.");
      } else if (error instanceof ErrorDeApi) {
        // 400/409: respuesta clara; la clave no se reutiliza con otro cuerpo.
        claveRef.current = null;
        setFallo(error.message);
      } else {
        setPendiente({ clave, cuerpo });
        setFallo("No se pudo enviar el mensaje. Tu conexión parece interrumpida.");
      }
    } finally {
      if (vivoRef.current) setEnviando(false);
      if (controladorRef.current === controlador) controladorRef.current = null;
    }
  }

  function alEnviar() {
    if (bloqueado || fase.soloLectura) return;
    const error = validar(texto);
    setErrorCampo(error);
    if (error) return;
    const cuerpo = texto.trim();
    if (claveRef.current?.cuerpo !== cuerpo) {
      claveRef.current = { clave: claveNueva(), cuerpo };
    }
    void enviar(cuerpo, claveRef.current.clave);
  }

  function alCambiar(valor: string) {
    setTexto(valor);
    if (errorCampo) setErrorCampo(validar(valor));
  }

  const idTexto = `mensaje-${viajeId}`;
  const idError = `${idTexto}-error`;
  const idConteo = `${idTexto}-conteo`;

  return (
    <Tarjeta como="section" aria-label="Mensajes del viaje" className="min-w-0">
      <div className="flex min-w-0 flex-col gap-4 p-4">
        <h2 className="text-seccion font-semibold text-texto">Mensajes</h2>
        {/* Único elemento vivo de la conversación: anuncia el resumen de
            mensajes nuevos, nunca la lista entera (H5). */}
        <output className="sr-only" aria-live="polite">
          {anuncio}
        </output>

        {consulta.isPending ? (
          <Esqueleto etiqueta="Cargando los mensajes" className="h-24 w-full" />
        ) : consulta.isError ? (
          <Aviso
            tono="error"
            acciones={
              <Boton variante="borde" onClick={() => void consulta.refetch()}>
                Reintentar
              </Boton>
            }
          >
            No se pudieron cargar los mensajes. Reintenta en un momento.
          </Aviso>
        ) : mensajes.length === 0 ? (
          <Vacio>Aún no hay mensajes en este viaje.</Vacio>
        ) : (
          <>
            {hayAnteriores || errorAnteriores ? (
              <div>
                <Boton
                  variante="borde"
                  cargando={cargandoAnteriores}
                  disabled={cargandoAnteriores}
                  onClick={() => void cargarAnteriores()}
                >
                  Ver mensajes anteriores
                </Boton>
                {errorAnteriores ? (
                  <p className="mt-2 text-cuerpo-chico text-retraso">
                    No se pudieron cargar los mensajes anteriores.
                  </p>
                ) : null}
              </div>
            ) : null}
            {/* oxlint-disable jsx-a11y/no-noninteractive-tabindex -- región desplazable: la lista debe poder recibir el foco para desplazarse con el teclado (R10) */}
            <section
              ref={scrollRef}
              aria-label="Lista de mensajes"
              tabIndex={0}
              onScroll={alDesplazarse}
              className="flex max-h-96 min-w-0 flex-col overflow-y-auto pr-1 outline-none focus-visible:foco"
            >
              <ul className="flex min-w-0 flex-col gap-4">
                {mensajes.map((mensaje) => (
                  <li key={mensaje.id} data-mensaje-id={mensaje.id} className="flex min-w-0 gap-3">
                    <Avatar nombre={mensaje.autor_nombre} tamano={36} decorativo />
                    <div className="flex min-w-0 flex-1 flex-col gap-1">
                      <p className="flex min-w-0 flex-wrap items-baseline gap-x-2">
                        <strong className="wrap-break-word text-cuerpo text-texto">
                          {mensaje.autor_nombre}
                        </strong>
                        <span className="text-etiqueta text-texto-2">
                          {ETIQUETAS_ORIGEN[mensaje.origen]}
                        </span>
                        <time
                          dateTime={mensaje.created_at}
                          className="text-etiqueta text-texto-tenue tabular-nums"
                        >
                          {formatearFechaHora(mensaje.created_at)}
                        </time>
                      </p>
                      {/* Texto literal: nunca HTML, aunque el cuerpo lo parezca. */}
                      <p className="wrap-break-word whitespace-pre-wrap text-cuerpo text-texto">
                        {mensaje.cuerpo}
                      </p>
                    </div>
                  </li>
                ))}
              </ul>
            </section>
            {/* oxlint-enable jsx-a11y/no-noninteractive-tabindex */}
            {sinLeer > 0 ? (
              <div>
                <Boton variante="borde" onClick={irAlFinal}>
                  {sinLeer} mensaje{sinLeer === 1 ? "" : "s"} nuevo{sinLeer === 1 ? "" : "s"}
                </Boton>
              </div>
            ) : null}
          </>
        )}

        {fase.soloLectura ? (
          <Aviso tono="info">
            No se pueden guardar cambios: la aplicación está en modo de solo lectura.
          </Aviso>
        ) : null}

        {fallo ? (
          <Aviso
            tono="error"
            acciones={
              pendiente ? (
                <>
                  <Boton
                    variante="borde"
                    cargando={enviando}
                    onClick={() => void enviar(pendiente.cuerpo, pendiente.clave)}
                  >
                    Reintentar
                  </Boton>
                  <Boton
                    variante="texto"
                    disabled={enviando}
                    onClick={() => {
                      setPendiente(null);
                      setFallo(null);
                    }}
                  >
                    Seguir editando
                  </Boton>
                </>
              ) : null
            }
          >
            {fallo}
          </Aviso>
        ) : null}

        <form
          className="flex min-w-0 flex-col gap-2"
          onSubmit={(evento) => {
            evento.preventDefault();
            alEnviar();
          }}
        >
          <label htmlFor={idTexto} className="text-cuerpo-chico font-medium text-texto">
            Mensaje
          </label>
          <Textarea
            id={idTexto}
            rows={3}
            value={texto}
            disabled={fase.soloLectura || bloqueado}
            aria-invalid={errorCampo ? true : undefined}
            aria-describedby={`${idConteo}${errorCampo ? ` ${idError}` : ""}`}
            placeholder="Escribe un mensaje para este viaje…"
            onChange={(evento) => alCambiar(evento.currentTarget.value)}
          />
          <div className="flex min-w-0 flex-wrap items-center justify-between gap-2">
            {errorCampo ? (
              <p id={idError} className="text-cuerpo-chico text-retraso">
                {errorCampo}
              </p>
            ) : (
              <span />
            )}
            <span id={idConteo} className="text-etiqueta text-texto-tenue tabular-nums">
              {texto.trim().length}/2000
            </span>
          </div>
          <div>
            <Boton
              type="submit"
              variante="principal"
              cargando={enviando}
              disabled={fase.soloLectura || bloqueado}
            >
              Enviar mensaje
            </Boton>
          </div>
        </form>
      </div>
    </Tarjeta>
  );
}
