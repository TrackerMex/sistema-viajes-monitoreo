// enlace-publico-seguimiento (19, parte 3, R11–R16): diálogo «Compartir
// seguimiento» y su botón. Con un envío sin respuesta los campos quedan
// bloqueados mientras «Reintentar» repite la misma operación con la misma
// clave, o «Seguir editando» la descarta y recarga antes de desbloquear;
// «Cancelar» siempre funciona y lo capturado no se pierde con un error.
import { Eye, Link2, Share2 } from "lucide-react";
import { useEffect, useRef, useState } from "react";

import {
  useEnlaceDeViaje,
  type CambioEnlace,
  type CuerpoEnlace,
  type VigenciaEnlace,
} from "../api/enlaces";
import { formatearFechaHora } from "../dominio/fechas";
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

interface ValoresIniciales {
  mostrarMapa: boolean;
  mostrarHorarios: boolean;
  mostrarOperador: boolean;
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
  // "" = sin cambio: la vigencia cuenta desde la creación (R3) y el tiempo
  // que falta no dice cuál opción era; mostrar una induciría un cambio.
  const [vigencia, setVigencia] = useState<VigenciaEnlace | "">("24h");
  const [iniciales, setIniciales] = useState<ValoresIniciales | null>(null);
  const [confirmandoBaja, setConfirmandoBaja] = useState(false);
  const [errorCopiar, setErrorCopiar] = useState(false);
  const entradaEnlace = useRef<HTMLInputElement | null>(null);
  const desactivarRef = useRef<HTMLButtonElement | null>(null);
  // Al cancelar la confirmación se devuelve el foco a «Desactivar enlace» (A):
  // si cayera en «Vista previa», un Enter sostenido abriría pestañas.
  const devolverFocoAlDesactivar = useRef(false);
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
      setIniciales({
        mostrarMapa: enlace.mostrar_mapa,
        mostrarHorarios: enlace.mostrar_horarios,
        mostrarOperador: enlace.mostrar_operador,
      });
      setVigencia(Date.parse(enlace.vence_el) > Date.now() ? "" : "24h");
    }
    // Solo al aparecer el enlace o al desbloquearse tras «Seguir editando».
  }, [enlace, reintentoPendiente]);

  const ahora = useAhora();

  // Al mostrar la confirmación de baja el foco va a «Cancelar» (R12/R15):
  // un segundo Enter no puede activar el botón destructivo.
  const cancelarBajaRef = useRef<HTMLButtonElement | null>(null);
  useEffect(() => {
    if (confirmandoBaja) cancelarBajaRef.current?.focus();
  }, [confirmandoBaja]);

  // A: al cancelar (no al desactivar) el foco vuelve al botón que abrió la
  // confirmación, ya de vuelta en la vista normal.
  useEffect(() => {
    if (confirmandoBaja || !devolverFocoAlDesactivar.current) return;
    devolverFocoAlDesactivar.current = false;
    desactivarRef.current?.focus();
  }, [confirmandoBaja]);

  // El panel de confirmación se cierra solo cuando el enlace deja de existir
  // (tras un 404/409 y la nueva consulta, R15/R16): el aviso «Ese enlace ya no
  // está activo.» sigue a la vista y el foco va a él, no a body.
  const avisoFalloRef = useRef<HTMLDivElement | null>(null);
  const enlacePrevioRef = useRef(enlace);
  useEffect(() => {
    const previo = enlacePrevioRef.current;
    enlacePrevioRef.current = enlace;
    if (confirmandoBaja && previo && !enlace) {
      setConfirmandoBaja(false);
      avisoFalloRef.current?.focus();
    }
  }, [enlace, confirmandoBaja]);

  // B: tras guardar o crear, el foco no queda en body. Se espera al cuadro en
  // que el enlace recargado (o el aviso del fallo) ya está en el DOM: la
  // consulta puede desmontar el campo un instante mientras recarga.
  const [focoTrasGuardar, setFocoTrasGuardar] = useState<"campo" | "aviso" | null>(null);
  const textoFallo = fallo?.mensaje ?? null;
  useEffect(() => {
    if (!focoTrasGuardar) return;
    if (focoTrasGuardar === "campo" && !entradaEnlace.current) return;
    setFocoTrasGuardar(null);
    if (focoTrasGuardar === "aviso") (avisoFalloRef.current ?? entradaEnlace.current)?.focus();
    else entradaEnlace.current?.focus();
  }, [focoTrasGuardar, enlace, textoFallo, guardando]);

  if (!puedeCompartir) return null;
  const vigente = enlace && Date.parse(enlace.vence_el) > ahora.getTime() ? enlace : null;
  const urlAbsoluta = vigente ? `${window.location.origin}${vigente.url}` : null;
  const bloqueado = reintentoPendiente || soloLectura;

  const cerrar = () => {
    gancho.cancelar();
    setAbierto(false);
    setConfirmandoBaja(false);
    setErrorCopiar(false);
  };

  const cuerpoCrear = (): CuerpoEnlace => ({
    mostrar_mapa: mostrarMapa,
    mostrar_horarios: mostrarHorarios,
    mostrar_operador: mostrarOperador,
    vigencia: vigencia || "24h",
  });

  // PATCH solo con lo que la persona cambió respecto del enlace cargado (R3):
  // la vigencia omitida conserva la que ya tenía el enlace activo.
  const cambioParaGuardar = (): CambioEnlace => {
    const cambio: CambioEnlace = {};
    if (!iniciales) return cambio;
    if (mostrarMapa !== iniciales.mostrarMapa) cambio.mostrar_mapa = mostrarMapa;
    if (mostrarHorarios !== iniciales.mostrarHorarios) cambio.mostrar_horarios = mostrarHorarios;
    if (mostrarOperador !== iniciales.mostrarOperador) cambio.mostrar_operador = mostrarOperador;
    if (vigencia) cambio.vigencia = vigencia;
    return cambio;
  };
  const sinCambios = Object.keys(cambioParaGuardar()).length === 0;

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
                onChange={(evento) =>
                  setVigencia(evento.currentTarget.value as VigenciaEnlace | "")
                }
              >
                {vigente ? (
                  <option value="" disabled>
                    Sin cambio (vence el {formatearFechaHora(vigente.vence_el)})
                  </option>
                ) : null}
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
                <div ref={avisoFalloRef} tabIndex={-1}>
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
                </div>
              ) : null}

              {confirmandoBaja ? (
                <div className="flex min-w-0 flex-col gap-3 rounded-tarjeta border border-borde bg-tarjeta p-4">
                  <p className="text-cuerpo text-texto wrap-break-word">
                    El enlace dejará de funcionar de inmediato y habrá que crear uno nuevo para
                    volver a compartir este viaje.
                  </p>
                  <div className="flex flex-wrap justify-end gap-3">
                    <Boton
                      ref={cancelarBajaRef}
                      variante="borde"
                      onClick={() => {
                        devolverFocoAlDesactivar.current = true;
                        setConfirmandoBaja(false);
                      }}
                    >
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
                        ref={desactivarRef}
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
                        disabled={deshabilitado || (vigente !== null && sinCambios)}
                        onClick={() => {
                          void (async () => {
                            const salioBien = vigente
                              ? await gancho.guardar(cambioParaGuardar())
                              : await gancho.crear(cuerpoCrear());
                            setFocoTrasGuardar(salioBien ? "campo" : "aviso");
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
