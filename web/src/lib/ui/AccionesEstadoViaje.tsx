// migracion-escritura-monitoreo, R13–R16, R30, R34–R42: acciones de estado de
// tramo, cambio de estado del viaje y reapertura con confirmación y advertencias.
import { useRef, useState, type ReactNode } from "react";

import type { components } from "../api/tipos";
import { CLAVES_GPS, gpsDe } from "../dominio/gpsManual";
import { Aviso } from "./Aviso";
import { Boton } from "./Boton";
import { Campo } from "./Campo";
import { Casilla } from "./Casilla";
import { Dialogo } from "./Dialogo";

type Viaje = components["schemas"]["Viaje"];
type Tramo = components["schemas"]["Tramo"];
type EstadoDeTramo = components["schemas"]["EstadoDeTramo"];
type EstadoDeViaje = components["schemas"]["EstadoDeViaje"];

export type AccionEstadoViaje = "estadoTramo" | "estadoViaje" | "reaperturas";

export interface PropsDeAccionesEstadoViaje {
  viaje: Viaje;
  tramo: Tramo;
  deshabilitado: boolean;
  guardando: boolean;
  aviso?: ReactNode;
  enviar: (accion: AccionEstadoViaje, cuerpo: Record<string, unknown>) => Promise<boolean>;
}

type DialogoActivo =
  | { tipo: "tramo"; estado: EstadoDeTramo; etiqueta: string }
  | { tipo: "viaje" }
  | { tipo: "reabrir" }
  | null;

const ETIQUETA_ESTADO_VIAJE: Record<EstadoDeViaje, string> = {
  planificado: "Planificado",
  en_curso: "En curso",
  completado: "Completado",
  cancelado: "Cancelado",
};

function tieneReales(tramo: Tramo): boolean {
  return Boolean(
    tramo.salida_patio_real ||
    tramo.cita_carga_real ||
    tramo.salida_carga_real ||
    tramo.descarga_real ||
    tramo.vacio_real ||
    tramo.regreso_origen_real,
  );
}

// Una marca de hora puede corresponder a seis conceptos pendientes.
function advertenciaGps(tramo: Tramo): string | null {
  const estados = gpsDe(tramo);
  if (CLAVES_GPS.some(({ clave }) => estados[clave] === "ok")) return null;
  const pendientes = CLAVES_GPS.filter(({ clave }) => estados[clave] === "pending").map(
    ({ etiqueta }) => etiqueta,
  );
  return pendientes.length
    ? `Falta validación GPS: ${pendientes.join(", ")}.`
    : "Falta validación GPS.";
}

function faltantesDeTramo(tramo: Tramo): string[] {
  const avisos: string[] = [];
  const horarios: [string, string | null | undefined][] = [
    ["Salida de patio", tramo.salida_patio_real],
    ["Cita de carga", tramo.cita_carga_real],
    ["Salida de carga", tramo.salida_carga_real],
    ["Descarga", tramo.descarga_real],
    ["Vacío", tramo.vacio_real],
  ];
  if (tramo.requiere_regreso_origen) horarios.push(["Regreso a origen", tramo.regreso_origen_real]);
  const faltantes = horarios.filter(([, hora]) => !hora?.trim()).map(([nombre]) => nombre);
  if (faltantes.length) avisos.push(`Faltan horarios reales: ${faltantes.join(", ")}.`);
  const gps = advertenciaGps(tramo);
  if (gps) avisos.push(gps);
  if (!tramo.operador_monitoreo?.trim()) {
    avisos.push("Falta asignar operador de monitoreo.");
  }
  if (!tramo.incidencias.length) {
    avisos.push("Sin incidencias registradas. Confirma que no aplica antes de cerrar.");
  }
  return avisos;
}

function advertenciasAlCompletarTramo(viaje: Viaje, tramo: Tramo): string[] {
  const avisos = faltantesDeTramo(tramo);
  const otrosAbiertos = (viaje.tramos ?? []).filter(
    (t) => t.id !== tramo.id && (t.estado === "pendiente" || t.estado === "en_curso"),
  );
  if (otrosAbiertos.length === 0) {
    avisos.push("Al completar este tramo se cerrará el viaje como completado.");
  } else if (!otrosAbiertos.some((t) => t.estado === "en_curso")) {
    const siguiente = otrosAbiertos
      .filter((t) => t.tramo_numero > tramo.tramo_numero && t.estado === "pendiente")
      .sort((a, b) => a.tramo_numero - b.tramo_numero)[0];
    if (siguiente) {
      avisos.push(`Al completar este tramo se activará el Tramo ${siguiente.tramo_numero}.`);
    }
  }
  return avisos;
}

function advertenciaAlCancelarTramo(viaje: Viaje, tramo: Tramo): string | null {
  const otrosNoCancelados = (viaje.tramos ?? []).filter(
    (t) => t.id !== tramo.id && t.estado !== "cancelado",
  );
  if (otrosNoCancelados.length === 0) {
    return "Al cancelar el último tramo activo, el viaje quedará cancelado.";
  }
  return null;
}

function opcionesEstadoViaje(viaje: Viaje): EstadoDeViaje[] {
  if (viaje.estado !== "planificado" && viaje.estado !== "en_curso") return [];
  const tramos = viaje.tramos ?? [];
  const hayAvance = tramos.some((t) => t.estado === "en_curso" || t.estado === "completado");
  const noCancelados = tramos.filter((t) => t.estado !== "cancelado");
  const todosCompletados =
    noCancelados.length > 0 && noCancelados.every((t) => t.estado === "completado");

  const destinos: EstadoDeViaje[] = [];
  if (viaje.estado !== "en_curso") destinos.push("en_curso");
  if (viaje.estado !== "planificado" && !hayAvance) destinos.push("planificado");
  destinos.push("completado");
  if (!todosCompletados) destinos.push("cancelado");
  return destinos;
}

function tramosReabribles(viaje: Viaje): Tramo[] {
  const tramos = viaje.tramos ?? [];
  if (viaje.estado === "cancelado") {
    return tramos.filter((t) => t.estado === "cancelado" || t.estado === "completado");
  }
  return tramos.filter((t) => t.estado === "completado");
}

function requiereSeleccionAlReabrir(viaje: Viaje): boolean {
  if (viaje.estado !== "cancelado") return true;
  const conservaNoCancelados = (viaje.tramos ?? []).some((t) => t.estado !== "cancelado");
  return !conservaNoCancelados;
}

export function AccionesEstadoViaje({
  viaje,
  tramo,
  deshabilitado,
  guardando,
  aviso,
  enviar,
}: PropsDeAccionesEstadoViaje) {
  const focoTrigger = useRef<HTMLElement | null>(null);
  const [dialogo, setDialogo] = useState<DialogoActivo>(null);
  const [estadoViajeDestino, setEstadoViajeDestino] = useState<EstadoDeViaje>("completado");
  const [motivo, setMotivo] = useState("");
  const [seleccionados, setSeleccionados] = useState<number[]>([]);
  const [errorMotivo, setErrorMotivo] = useState<string | undefined>();
  const [errorSeleccion, setErrorSeleccion] = useState<string | undefined>();

  const viajeAbierto = viaje.estado === "planificado" || viaje.estado === "en_curso";
  const tramoAbierto =
    viajeAbierto && (tramo.estado === "pendiente" || tramo.estado === "en_curso");
  const bloqueado = deshabilitado || guardando;

  const accionesTramo: {
    estado: EstadoDeTramo;
    etiqueta: string;
    variante?: "borde" | "destructivo";
  }[] = [];
  if (tramoAbierto) {
    if (tramo.estado === "pendiente") {
      accionesTramo.push({ estado: "en_curso", etiqueta: "Iniciar tramo" });
    } else if (!tieneReales(tramo)) {
      accionesTramo.push({
        estado: "pendiente",
        etiqueta: "Devolver a pendiente",
        variante: "borde",
      });
    }
    accionesTramo.push({ estado: "completado", etiqueta: "Completar tramo" });
    accionesTramo.push({
      estado: "cancelado",
      etiqueta: "Cancelar tramo",
      variante: "destructivo",
    });
  }

  const destinosViaje = opcionesEstadoViaje(viaje);
  const reabribles = tramosReabribles(viaje);
  const puedeReabrir =
    reabribles.length > 0 || (viaje.estado === "cancelado" && !requiereSeleccionAlReabrir(viaje));

  if (accionesTramo.length === 0 && destinosViaje.length === 0 && !puedeReabrir) {
    return null;
  }

  const abrirDialogoTramo = (
    evento: React.MouseEvent<HTMLButtonElement>,
    estado: EstadoDeTramo,
    etiqueta: string,
  ) => {
    focoTrigger.current = evento.currentTarget;
    setDialogo({ tipo: "tramo", estado, etiqueta });
  };

  const abrirDialogoViaje = (evento: React.MouseEvent<HTMLButtonElement>) => {
    focoTrigger.current = evento.currentTarget;
    setEstadoViajeDestino(destinosViaje[0] ?? "completado");
    setDialogo({ tipo: "viaje" });
  };

  const abrirDialogoReabrir = (evento: React.MouseEvent<HTMLButtonElement>) => {
    focoTrigger.current = evento.currentTarget;
    const preseleccion = reabribles.some((t) => t.id === tramo.id)
      ? [tramo.id]
      : reabribles[0]
        ? [reabribles[0].id]
        : [];
    setSeleccionados(preseleccion);
    setMotivo("");
    setErrorMotivo(undefined);
    setErrorSeleccion(undefined);
    setDialogo({ tipo: "reabrir" });
  };

  const alternarTramo = (id: number) => {
    setSeleccionados((prev) => (prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id]));
    setErrorSeleccion(undefined);
  };

  const confirmar = async () => {
    if (!dialogo) return;
    if (dialogo.tipo === "tramo") {
      const ok = await enviar("estadoTramo", { estado: dialogo.estado });
      if (ok) setDialogo(null);
      return;
    }
    if (dialogo.tipo === "viaje") {
      const ok = await enviar("estadoViaje", { estado: estadoViajeDestino });
      if (ok) setDialogo(null);
      return;
    }
    const limpio = motivo.trim();
    let invalido = false;
    if (limpio.length < 10 || limpio.length > 500) {
      setErrorMotivo("El motivo debe tener entre 10 y 500 caracteres.");
      invalido = true;
    }
    if (requiereSeleccionAlReabrir(viaje) && seleccionados.length === 0) {
      setErrorSeleccion("Selecciona al menos un tramo para reabrir.");
      invalido = true;
    }
    if (invalido) return;

    const ok = await enviar("reaperturas", {
      motivo: limpio,
      tramos: seleccionados,
    });
    if (ok) setDialogo(null);
  };

  const advertenciasTramo =
    dialogo?.tipo === "tramo"
      ? dialogo.estado === "completado"
        ? advertenciasAlCompletarTramo(viaje, tramo)
        : dialogo.estado === "cancelado"
          ? [advertenciaAlCancelarTramo(viaje, tramo)].filter((x): x is string => x !== null)
          : []
      : [];

  const advertenciasViaje =
    dialogo?.tipo === "viaje"
      ? estadoViajeDestino === "completado"
        ? [
            "Se completarán los tramos abiertos y se cerrará el viaje.",
            ...(viaje.tramos ?? [])
              .filter((t) => t.estado === "pendiente" || t.estado === "en_curso")
              .flatMap((t) =>
                faltantesDeTramo(t).map((aviso) => `Tramo ${t.tramo_numero} · ${aviso}`),
              ),
          ]
        : estadoViajeDestino === "cancelado"
          ? ["Se cancelarán los tramos abiertos y se conservarán los ya completados."]
          : []
      : [];

  const tituloDialogo =
    dialogo?.tipo === "tramo"
      ? dialogo.etiqueta
      : dialogo?.tipo === "viaje"
        ? "Cambiar estado del viaje"
        : "Reabrir viaje";

  return (
    <div className="flex min-w-0 flex-wrap items-center gap-3">
      {accionesTramo.map((accion) => (
        <Boton
          key={accion.estado}
          variante={accion.variante ?? "borde"}
          disabled={bloqueado}
          onClick={(e) => abrirDialogoTramo(e, accion.estado, accion.etiqueta)}
        >
          {accion.etiqueta}
        </Boton>
      ))}
      {destinosViaje.length > 0 ? (
        <Boton variante="borde" disabled={bloqueado} onClick={abrirDialogoViaje}>
          Cambiar estado
        </Boton>
      ) : null}
      {puedeReabrir ? (
        <Boton variante="borde" disabled={bloqueado} onClick={abrirDialogoReabrir}>
          Reabrir viaje
        </Boton>
      ) : null}

      <Dialogo
        titulo={tituloDialogo}
        abierto={dialogo !== null}
        alCambiar={(abierto) => {
          if (!abierto && !guardando) setDialogo(null);
        }}
        devolverFoco={focoTrigger}
      >
        <div className="flex min-w-0 flex-col gap-4">
          <p className="text-cuerpo-chico text-texto-2 wrap-break-word">
            Viaje {viaje.folio} · Tramo {tramo.tramo_numero}
          </p>

          {dialogo?.tipo === "tramo" && advertenciasTramo.length > 0 ? (
            <Aviso tono="info" titulo="Antes de confirmar">
              <ul className="list-disc space-y-1 pl-4">
                {advertenciasTramo.map((texto, i) => (
                  <li key={i} className="wrap-break-word">
                    {texto}
                  </li>
                ))}
              </ul>
            </Aviso>
          ) : null}

          {dialogo?.tipo === "viaje" ? (
            <>
              <Campo
                tipo="seleccion"
                etiqueta="Nuevo estado del viaje"
                value={estadoViajeDestino}
                disabled={bloqueado}
                onChange={(e) => setEstadoViajeDestino(e.target.value as EstadoDeViaje)}
              >
                {destinosViaje.map((estado) => (
                  <option key={estado} value={estado}>
                    {ETIQUETA_ESTADO_VIAJE[estado]}
                  </option>
                ))}
              </Campo>
              {advertenciasViaje.length > 0 ? (
                <Aviso tono="info" titulo="Advertencia de cierre">
                  <ul className="list-disc space-y-1 pl-4">
                    {advertenciasViaje.map((texto, i) => (
                      <li key={i} className="wrap-break-word">
                        {texto}
                      </li>
                    ))}
                  </ul>
                </Aviso>
              ) : null}
            </>
          ) : null}

          {dialogo?.tipo === "reabrir" ? (
            <>
              {reabribles.length > 0 ? (
                <fieldset className="flex min-w-0 flex-col gap-2">
                  <legend className="text-cuerpo-chico font-medium text-texto">
                    Tramos a reabrir
                  </legend>
                  {reabribles.map((t) => (
                    <Casilla
                      key={t.id}
                      marcada={seleccionados.includes(t.id)}
                      deshabilitado={bloqueado}
                      alCambiar={() => alternarTramo(t.id)}
                      etiqueta={`Tramo ${t.tramo_numero} (${t.origen ?? "Origen"} → ${t.destino ?? "Destino"})`}
                    />
                  ))}
                  {errorSeleccion ? (
                    <p role="alert" className="text-cuerpo-chico text-retraso">
                      {errorSeleccion}
                    </p>
                  ) : null}
                </fieldset>
              ) : null}

              <Campo
                tipo="texto"
                etiqueta="Motivo de reapertura"
                obligatorio
                value={motivo}
                disabled={bloqueado}
                {...(errorMotivo ? { error: errorMotivo } : {})}
                ayuda="Entre 10 y 500 caracteres. Quedará en la bitácora del viaje."
                onChange={(e) => {
                  setMotivo(e.target.value);
                  if (errorMotivo) setErrorMotivo(undefined);
                }}
              />
            </>
          ) : null}

          {aviso}

          <div className="flex flex-wrap justify-end gap-3 pt-2">
            <Boton variante="borde" disabled={guardando} onClick={() => setDialogo(null)}>
              Cancelar
            </Boton>
            <Boton
              variante={
                dialogo?.tipo === "tramo" && dialogo.estado === "cancelado"
                  ? "destructivo"
                  : "principal"
              }
              disabled={deshabilitado && !guardando}
              cargando={guardando}
              onClick={() => void confirmar()}
            >
              Confirmar
            </Boton>
          </div>
        </div>
      </Dialogo>
    </div>
  );
}
