// enlace-publico-seguimiento (19, parte 3, R11–R16): diálogo «Compartir
// seguimiento» y su botón. Con un envío sin respuesta los campos quedan
// bloqueados mientras «Reintentar» repite la misma operación con la misma
// clave, o «Seguir editando» la descarta y recarga antes de desbloquear;
// «Cancelar» siempre funciona y lo capturado no se pierde con un error.
import { Eye, Link2, Share2 } from "lucide-react";
import { useEffect, useRef, useState } from "react";

import {
  useEnlaceDeViaje,
  type CuerpoEnlace,
  type EnlaceDeViaje,
  type VigenciaEnlace,
} from "../api/enlaces";
import type { ClienteApi } from "../auth/api";
import { Aviso } from "./Aviso";
import { Boton } from "./Boton";
import { Campo } from "./Campo";
import { Dialogo } from "./Dialogo";
import { Esqueleto } from "./Esqueleto";
import { Interruptor } from "./Interruptor";
import { useAhora } from "../useAhora";
import { useConfirmacion } from "./Toast";

export interface PropsDeDialogoCompartir {
  api: ClienteApi;
  viajeId: number;
  folio: string;
  /** «<folio> · <origen> → <destino>» del tramo en curso. */
  subtitulo: string;
  /** Sin permiso de compartir (p. ej. `cliente_lector`) no se dibuja el botón. */
  puedeCompartir?: boolean;
}

function vigenciaDesde(enlace: EnlaceDeViaje): VigenciaEnlace {
  const restante = Date.parse(enlace.vence_el) - Date.now();
  if (Number.isNaN(restante) || restante <= 36 * 3_600_000) return "24h";
  if (restante <= 8 * 24 * 3_600_000) return "7d";
  return "30d";
}

export function DialogoCompartir({
  api,
  viajeId,
  folio,
  subtitulo,
  puedeCompartir = true,
}: PropsDeDialogoCompartir) {
  const [abierto, setAbierto] = useState(false);
  const focoTrigger = useRef<HTMLElement | null>(null);
  const anunciar = useConfirmacion();
  const gancho = useEnlaceDeViaje(api, viajeId, abierto);
  const {
    enlace,
    cargandoEnlace,
    errorEnlace,
    reintentarCarga,
    guardando,
    deshabilitado,
    soloLectura,
    reintentoPendiente,
    fallo,
    reintentar,
  } = gancho;

  const [mostrarMapa, setMostrarMapa] = useState(true);
  const [mostrarHorarios, setMostrarHorarios] = useState(true);
  const [mostrarOperador, setMostrarOperador] = useState(false);
  const [vigencia, setVigencia] = useState<VigenciaEnlace>("24h");
  const [confirmandoBaja, setConfirmandoBaja] = useState(false);
  const [errorCopiar, setErrorCopiar] = useState(false);
  const entradaEnlace = useRef<HTMLInputElement | null>(null);
  const bloqueadoPrevio = useRef(reintentoPendiente);

  // Al cargar (o recargar tras descartar un reintento) el enlace manda en los
  // interruptores; lo capturado a mano se conserva mientras tanto.
  useEffect(() => {
    const fueBloqueado = bloqueadoPrevio.current;
    bloqueadoPrevio.current = reintentoPendiente;
    if (enlace && (!fueBloqueado || !reintentoPendiente)) {
      setMostrarMapa(enlace.mostrar_mapa);
      setMostrarHorarios(enlace.mostrar_horarios);
      setMostrarOperador(enlace.mostrar_operador);
      setVigencia(vigenciaDesde(enlace));
    }
    // Solo al aparecer el enlace o al desbloquearse tras «Seguir editando».
  }, [enlace, reintentoPendiente]);

  if (!puedeCompartir) return null;

  const ahora = useAhora();
  const vigente = enlace && Date.parse(enlace.vence_el) > ahora.getTime() ? enlace : null;
  const urlAbsoluta = vigente ? `${window.location.origin}${vigente.url}` : null;
  const bloqueado = reintentoPendiente || soloLectura;

  const cerrar = () => {
    gancho.cancelar();
    setAbierto(false);
    setConfirmandoBaja(false);
    setErrorCopiar(false);
  };

  const cuerpo = (): CuerpoEnlace => ({
    mostrar_mapa: mostrarMapa,
    mostrar_horarios: mostrarHorarios,
    mostrar_operador: mostrarOperador,
    vigencia,
  });

  const copiar = async () => {
    if (!urlAbsoluta) return;
    try {
      await navigator.clipboard.writeText(urlAbsoluta);
      setErrorCopiar(false);
      anunciar?.("Enlace copiado.");
    } catch {
      setErrorCopiar(true);
      entradaEnlace.current?.focus();
      entradaEnlace.current?.select();
    }
  };

  const vistaPrevia = () => {
    if (urlAbsoluta) window.open(urlAbsoluta, "_blank", "noopener,noreferrer");
  };

  // Un 401 no llega aquí: el cliente de sesión cierra la sesión y lleva a
  // /entrar (flujo global de la 4); este aviso es para los demás errores.
  const textoFallo = fallo?.mensaje ?? null;

  return (
    <>
      <Boton
        variante="borde"
        icono={Share2}
        onClick={(evento) => {
          focoTrigger.current = evento.currentTarget;
          setAbierto(true);
        }}
      >
        Compartir seguimiento
      </Boton>
      <Dialogo
        titulo="Compartir seguimiento"
        abierto={abierto}
        devolverFoco={focoTrigger}
        alCambiar={(valor) => {
          if (!valor) cerrar();
        }}
      >
        <form
          noValidate
          className="flex min-w-0 flex-col gap-4"
          onSubmit={(evento) => evento.preventDefault()}
        >
          <p className="text-cuerpo-chico text-texto-tenue wrap-anywhere">{subtitulo || folio}</p>

          {cargandoEnlace ? (
            <Esqueleto etiqueta="Cargando el enlace del viaje" className="min-h-24" />
          ) : errorEnlace && !enlace ? (
            <Aviso
              tono="error"
              acciones={
                <Boton variante="borde" onClick={reintentarCarga}>
                  Reintentar
                </Boton>
              }
            >
              No se pudo cargar el enlace. Vuelve a intentarlo.
            </Aviso>
          ) : (
            <>
              {enlace && urlAbsoluta ? (
                <div className="flex min-w-0 items-end gap-2">
                  <div className="min-w-0 flex-1">
                    <Campo
                      tipo="texto"
                      id="portal-enlace-url"
                      etiqueta="Enlace público"
                      readOnly
                      value={urlAbsoluta}
                      ref={entradaEnlace}
                    />
                  </div>
                  <Boton variante="borde" icono={Link2} onClick={() => void copiar()}>
                    Copiar enlace
                  </Boton>
                </div>
              ) : null}
              {errorCopiar ? (
                <Aviso tono="error">No se pudo copiar. Selecciónalo y usa Ctrl C.</Aviso>
              ) : null}
              {enlace && !vigente ? (
                <Aviso tono="info">Este enlace venció. Crea uno nuevo.</Aviso>
              ) : null}
              {vigente && !soloLectura ? (
                <Aviso tono="info">
                  Ya hay un enlace activo: guardar conserva este enlace. Si lo desactivas, dejará de
                  funcionar al instante.
                </Aviso>
              ) : null}

              <fieldset className="flex min-w-0 flex-col gap-1">
                <legend className="text-cuerpo-chico font-medium text-texto">
                  Información visible
                </legend>
                <Interruptor
                  etiqueta="Mapa de la ruta"
                  marcada={mostrarMapa}
                  deshabilitado={bloqueado}
                  alCambiar={setMostrarMapa}
                />
                <Interruptor
                  etiqueta="Horarios programados y reales"
                  marcada={mostrarHorarios}
                  deshabilitado={bloqueado}
                  alCambiar={setMostrarHorarios}
                />
                <Interruptor
                  etiqueta="Nombre del operador"
                  marcada={mostrarOperador}
                  deshabilitado={bloqueado}
                  alCambiar={setMostrarOperador}
                />
              </fieldset>

              <Campo
                tipo="seleccion"
                id="portal-enlace-vigencia"
                etiqueta="Vigencia del enlace"
                disabled={bloqueado}
                value={vigencia}
                onChange={(evento) => setVigencia(evento.currentTarget.value as VigenciaEnlace)}
              >
                <option value="24h">24 horas</option>
                <option value="7d">7 días</option>
                <option value="30d">30 días</option>
              </Campo>

              <Aviso tono="info">
                No se envían correos ni mensajes. Comparte el enlace por tu cuenta.
              </Aviso>
              {soloLectura ? (
                <Aviso tono="info">
                  La aplicación está en modo de solo lectura: el enlace vigente se muestra, pero no
                  se pueden hacer cambios.
                </Aviso>
              ) : null}

              {textoFallo ? (
                <Aviso
                  tono="error"
                  acciones={
                    reintentar && !soloLectura ? (
                      <>
                        <Boton variante="borde" onClick={() => void reintentar()}>
                          Reintentar
                        </Boton>
                        <Boton variante="borde" onClick={() => void gancho.seguirEditando()}>
                          Seguir editando
                        </Boton>
                      </>
                    ) : reintentoPendiente ? (
                      <Boton variante="borde" onClick={() => void gancho.seguirEditando()}>
                        Reintentar la recarga
                      </Boton>
                    ) : null
                  }
                >
                  {textoFallo}
                  {reintentoPendiente ? " Los campos quedan bloqueados mientras tanto." : null}
                </Aviso>
              ) : null}

              {confirmandoBaja ? (
                <div className="flex min-w-0 flex-col gap-3 rounded-tarjeta border border-borde bg-tarjeta p-4">
                  <p className="text-cuerpo text-texto wrap-break-word">
                    El enlace dejará de funcionar de inmediato y habrá que crear uno nuevo para
                    volver a compartir este viaje.
                  </p>
                  <div className="flex flex-wrap justify-end gap-3">
                    <Boton variante="borde" onClick={() => setConfirmandoBaja(false)}>
                      Cancelar
                    </Boton>
                    <Boton
                      variante="destructivo"
                      cargando={guardando}
                      onClick={() => {
                        void (async () => {
                          if (await gancho.desactivar()) setConfirmandoBaja(false);
                        })();
                      }}
                    >
                      Desactivar enlace
                    </Boton>
                  </div>
                </div>
              ) : (
                <div className="flex flex-wrap items-center justify-between gap-3 pt-2">
                  <Boton variante="texto" onClick={cerrar}>
                    Cancelar
                  </Boton>
                  <div className="flex flex-wrap items-center gap-3">
                    <Boton
                      variante="borde"
                      icono={Eye}
                      disabled={!urlAbsoluta}
                      onClick={vistaPrevia}
                    >
                      Vista previa
                    </Boton>
                    {vigente && !soloLectura ? (
                      <Boton
                        variante="destructivo"
                        disabled={deshabilitado}
                        onClick={() => setConfirmandoBaja(true)}
                      >
                        Desactivar enlace
                      </Boton>
                    ) : null}
                    {!soloLectura ? (
                      <Boton
                        type="submit"
                        cargando={guardando}
                        disabled={deshabilitado}
                        onClick={() => {
                          void (async () => {
                            if (vigente) await gancho.guardar(cuerpo());
                            else await gancho.crear(cuerpo());
                          })();
                        }}
                      >
                        {vigente ? "Guardar cambios" : "Crear enlace"}
                      </Boton>
                    ) : null}
                  </div>
                </div>
              )}
            </>
          )}
        </form>
      </Dialogo>
    </>
  );
}
