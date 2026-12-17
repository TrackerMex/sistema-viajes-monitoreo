// Aviso al operador por WhatsApp (migracion-mensajes-viaje, R11): solo en
// la vista de monitoreo del detalle. La URL `wa.me` se abre solo tras un
// 201 confirmado; el teléfono nunca se muestra en la interfaz. Como el
// navegador puede bloquear la pestaña abierta tras esperar a la API, el
// diálogo queda abierto con un enlace «Abrir WhatsApp» de respaldo a esa
// misma URL: usarlo no vuelve a registrar el aviso. Los tipos son locales y
// copian la forma de R6 hasta que se publique el contrato (parte 1).
import { MessageCircle } from "lucide-react";
import { useRef, useState } from "react";

import { ErrorDeApi, type ClienteApi, type RutaDeApi } from "../auth/api";
import { useFase } from "../api/fase";
import { Aviso } from "./Aviso";
import { Boton, VARIANTES_BOTON } from "./Boton";
import { Dialogo } from "./Dialogo";
import { useConfirmacion } from "./Toast";
import { Textarea } from "./shadcn/textarea";

/** La respuesta de `POST /api/v2/viajes/{id}/avisos-operador` (R6). */
interface RespuestaAviso {
  wa_me_url: string;
}

export interface PropsDeDialogoAviso {
  api: ClienteApi;
  viajeId: number;
}

const MAXIMO = 1000;

export function DialogoAvisoOperador({ api, viajeId }: PropsDeDialogoAviso) {
  const confirmar = useConfirmacion();
  const fase = useFase(api);
  const [abierto, setAbierto] = useState(false);
  const [texto, setTexto] = useState("");
  const [errorCampo, setErrorCampo] = useState<string | null>(null);
  const [fallo, setFallo] = useState<string | null>(null);
  const [enviando, setEnviando] = useState(false);
  const [pendiente, setPendiente] = useState<{ clave: string; cuerpo: string } | null>(null);
  // Respaldo tras el 201: URL de WhatsApp ya registrada, por si el navegador
  // bloqueó la pestaña automática. Se limpia al abrir de nuevo o reenviar.
  const [enlaceWa, setEnlaceWa] = useState<string | null>(null);
  const claveRef = useRef<string | null>(null);
  const controladorRef = useRef<AbortController | null>(null);
  const botonRef = useRef<HTMLElement | null>(null);

  const bloqueado = enviando || pendiente !== null;

  function validar(valor: string): string | null {
    const recortado = valor.trim();
    if (recortado.length === 0) return "Escribe el aviso para el operador.";
    if (recortado.length > MAXIMO) return "El aviso puede tener hasta 1000 caracteres.";
    return null;
  }

  async function enviar(cuerpo: string, clave: string) {
    const controlador = new AbortController();
    controladorRef.current = controlador;
    setEnviando(true);
    setFallo(null);
    setEnlaceWa(null);
    try {
      const ruta = `/api/v2/viajes/${viajeId}/avisos-operador` as RutaDeApi;
      const respuesta = (await api(ruta, {
        method: "POST",
        headers: { "Content-Type": "application/json", "Idempotency-Key": clave },
        body: JSON.stringify({ mensaje: cuerpo }),
        signal: controlador.signal,
      })) as RespuestaAviso;
      // Solo tras el 201: aviso en la bitácora (Toast) y pestaña nueva. El
      // diálogo no se cierra: queda el enlace de respaldo por si el navegador
      // bloqueó la pestaña (con noopener no se puede saber si se abrió).
      confirmar?.("Aviso registrado en la bitácora");
      window.open(respuesta.wa_me_url, "_blank", "noopener,noreferrer");
      setEnlaceWa(respuesta.wa_me_url);
      setTexto("");
      setErrorCampo(null);
      setPendiente(null);
      claveRef.current = null;
    } catch (error) {
      if (controlador.signal.aborted) return;
      if (error instanceof ErrorDeApi && error.codigo === "solo_lectura") {
        setFallo(error.message);
      } else if (error instanceof ErrorDeApi && (error.estado === 0 || error.estado >= 500)) {
        setPendiente({ clave, cuerpo });
        setFallo("No se pudo registrar el aviso. Tu conexión parece interrumpida.");
      } else if (error instanceof ErrorDeApi) {
        setFallo(error.message);
      } else {
        setPendiente({ clave, cuerpo });
        setFallo("No se pudo registrar el aviso. Tu conexión parece interrumpida.");
      }
    } finally {
      setEnviando(false);
      controladorRef.current = null;
    }
  }

  function alConfirmar() {
    if (bloqueado || fase.soloLectura) return;
    const error = validar(texto);
    setErrorCampo(error);
    if (error) return;
    claveRef.current ??= crypto.randomUUID();
    void enviar(texto.trim(), claveRef.current);
  }

  function alCerrar() {
    // Cancelar siempre funciona, también a medio envío; lo capturado se
    // conserva en el estado para la próxima apertura.
    controladorRef.current?.abort();
    setEnviando(false);
    setAbierto(false);
  }

  const idTexto = `aviso-operador-${viajeId}`;
  const idError = `${idTexto}-error`;
  const idConteo = `${idTexto}-conteo`;

  return (
    <>
      <Boton
        variante="borde"
        icono={MessageCircle}
        onClick={(evento) => {
          botonRef.current = evento.currentTarget;
          setEnlaceWa(null);
          setAbierto(true);
        }}
      >
        Avisar al operador por WhatsApp
      </Boton>
      <Dialogo
        titulo="Avisar al operador por WhatsApp"
        abierto={abierto}
        alCambiar={(siguiente) => {
          if (siguiente) setAbierto(true);
          else alCerrar();
        }}
        devolverFoco={botonRef}
      >
        <div className="flex min-w-0 flex-col gap-4">
          {fase.soloLectura ? (
            <Aviso tono="info">
              No se pueden guardar cambios: la aplicación está en solo lectura.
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
          {enlaceWa ? (
            <Aviso
              tono="exito"
              titulo="Aviso registrado en la bitácora"
              acciones={
                <a
                  className={VARIANTES_BOTON.principal}
                  href={enlaceWa}
                  target="_blank"
                  rel="noopener noreferrer"
                >
                  Abrir WhatsApp
                </a>
              }
            >
              Si la pestaña de WhatsApp no se abrió, ábrela desde este enlace. El aviso ya quedó
              registrado y no se enviará otra vez.
            </Aviso>
          ) : null}
          <form
            className="flex min-w-0 flex-col gap-2"
            onSubmit={(evento) => {
              evento.preventDefault();
              alConfirmar();
            }}
          >
            <label htmlFor={idTexto} className="text-cuerpo-chico font-medium text-texto">
              Mensaje para el operador
            </label>
            <Textarea
              id={idTexto}
              rows={4}
              value={texto}
              disabled={fase.soloLectura || bloqueado}
              aria-invalid={errorCampo ? true : undefined}
              aria-describedby={`${idConteo}${errorCampo ? ` ${idError}` : ""}`}
              placeholder="Escribe el aviso que recibirá el operador…"
              onChange={(evento) => {
                setTexto(evento.currentTarget.value);
                if (errorCampo) setErrorCampo(validar(evento.currentTarget.value));
              }}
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
                {texto.trim().length}/1000
              </span>
            </div>
            <div className="flex min-w-0 flex-wrap justify-end gap-2">
              <Boton variante="texto" onClick={alCerrar}>
                Cancelar
              </Boton>
              <Boton
                type="submit"
                variante="principal"
                cargando={enviando}
                disabled={fase.soloLectura || bloqueado}
              >
                Enviar aviso
              </Boton>
            </div>
          </form>
        </div>
      </Dialogo>
    </>
  );
}
