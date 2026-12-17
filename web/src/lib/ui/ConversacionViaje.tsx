// Conversación del viaje (migracion-mensajes-viaje, R10 y su parte de R13):
// lista de mensajes con su origen y formulario de envío. Los tipos son
// locales y copian las formas de R2/R3 de la spec; cuando la parte 1 publique
// el contrato (contrato-listo.md) se cambian por los generados sin tocar la
// pantalla. El área de texto es propia de esta feature (enmienda técnica:
// no se toca Campo.tsx) sobre el `Textarea` de shadcn ya tematizado.
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useRef, useState } from "react";

import { ErrorDeApi, type ClienteApi, type RutaDeApi } from "../auth/api";
import { useFase } from "../api/fase";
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
export interface MensajeDeViaje {
  id: number;
  viaje_id: number;
  autor_nombre: string;
  origen: "monitoreo" | "cliente" | "regla";
  cuerpo: string;
  regla_proponente: string | null;
  created_at: string;
}

interface RespuestaMensajes {
  mensajes: MensajeDeViaje[];
  total: number;
  pagina: number;
  limite: number;
}

export interface PropsDeConversacion {
  api: ClienteApi;
  viajeId: number;
}

const MAXIMO = 2000;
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

export function ConversacionViaje({ api, viajeId }: PropsDeConversacion) {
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
  const claveRef = useRef<string | null>(null);

  const claveConsulta = ["viaje-mensajes", viajeId] as const;
  const consulta = useQuery<RespuestaMensajes>({
    queryKey: claveConsulta,
    retry: false,
    refetchInterval: INTERVALO_SONDEO_MS,
    queryFn: async ({ signal }) => {
      const ruta = `/api/v2/viajes/${viajeId}/mensajes?limite=100` as RutaDeApi;
      return api(ruta, { signal });
    },
  });

  const mensajes = consulta.data?.mensajes ?? [];
  const bloqueado = enviando || pendiente !== null;

  function validar(valor: string): string | null {
    const recortado = valor.trim();
    if (recortado.length === 0) return "Escribe un mensaje.";
    if (recortado.length > MAXIMO) return "El mensaje puede tener hasta 2000 caracteres.";
    return null;
  }

  async function enviar(cuerpo: string, clave: string) {
    setEnviando(true);
    setFallo(null);
    try {
      const ruta = `/api/v2/viajes/${viajeId}/mensajes` as RutaDeApi;
      await api(ruta, {
        method: "POST",
        headers: { "Content-Type": "application/json", "Idempotency-Key": clave },
        body: JSON.stringify({ cuerpo }),
      });
      setTexto("");
      setErrorCampo(null);
      setPendiente(null);
      claveRef.current = null;
      confirmar?.("Mensaje enviado.");
      await queryClient.invalidateQueries({ queryKey: claveConsulta });
    } catch (error) {
      if (error instanceof ErrorDeApi && error.codigo === "solo_lectura") {
        // Respuesta clara del servidor: se enseña su texto y el borrador
        // queda editable (la fase también se entera por el cliente).
        setFallo(error.message);
      } else if (error instanceof ErrorDeApi && (error.estado === 0 || error.estado >= 500)) {
        // Sin respuesta clara: el envío pudo confirmarse. Se bloquea el
        // texto y reintentar repite cuerpo y clave exactos.
        setPendiente({ clave, cuerpo });
        setFallo("No se pudo enviar el mensaje. Tu conexión parece interrumpida.");
      } else if (error instanceof ErrorDeApi) {
        setFallo(error.message);
      } else {
        setPendiente({ clave, cuerpo });
        setFallo("No se pudo enviar el mensaje. Tu conexión parece interrumpida.");
      }
    } finally {
      setEnviando(false);
    }
  }

  function alEnviar() {
    if (bloqueado || fase.soloLectura) return;
    const error = validar(texto);
    setErrorCampo(error);
    if (error) return;
    claveRef.current ??= claveNueva();
    void enviar(texto.trim(), claveRef.current);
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
          <ul className="flex min-w-0 flex-col gap-4">
            {mensajes.map((mensaje) => (
              <li key={mensaje.id} className="flex min-w-0 gap-3">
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
                      claveRef.current = null;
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
            onBlur={() => setErrorCampo(validar(texto))}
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
