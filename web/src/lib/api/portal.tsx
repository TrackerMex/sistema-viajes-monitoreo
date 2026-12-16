// migracion-portal-cliente (15, parte D): envío de los catálogos del portal
// (unidades, operadores y contactos) sobre el cliente de la sesión. Parte del
// patrón de `operacion.tsx` (13) sin modificarlo, con lo que el encargo de
// esta parte pide expresamente:
// - `Idempotency-Key` nueva por operación y reintento idéntico (mismos
//   cuerpo y cabeceras) tras un fallo incierto; `If-Match` solo cuando la
//   operación actúa sobre una fila existente (PATCH/DELETE, R9).
// - `cancelar()` aborta el intento en curso y resuelve el envío original en
//   falso: con la red caída el diálogo siempre se puede cerrar, sin un botón
//   girando sin fin. Un intento también se aborta a los 20 s.
// - 409 `conflicto` (la versión cambió): no ofrece reintentar el envío.
//   `actualizar()` recarga las consultas del portal y solo limpia el aviso
//   si la recarga termina bien; si falla, el aviso y lo capturado se quedan.
// - Con un reintento pendiente los campos del diálogo quedan bloqueados
//   (`reintentoPendiente`): «Reintentar» repite la misma foto con la misma
//   clave, y «Seguir editando» (`seguirEditando()`) descarta el intento,
//   recarga los datos —el primer envío pudo haber llegado— y solo entonces
//   desbloquea; el siguiente guardado lleva una clave nueva.
// - Los demás errores guardan su código (`fallo`) para que cada diálogo lo
//   ponga bajo su campo (R66); 503 `solo_lectura` es definitivo (R42).
import { useQueryClient } from "@tanstack/react-query";
import { useCallback, useRef, useState } from "react";

import { ErrorDeApi, type ClienteApi, type RutaDeApi } from "../auth/api";
import { useConfirmacion } from "../ui/Toast";
import { useFase } from "./fase";

export interface FalloDeOperacion {
  estado: number;
  codigo: string;
  mensaje: string;
}

export type MetodoPortal = "POST" | "PATCH" | "DELETE";

interface OperacionPortal {
  ruta: RutaDeApi;
  metodo: MetodoPortal;
  cuerpo: string | undefined;
  version: string | undefined;
  clave: string;
  exito: string;
  resolver?: (confirmada: boolean) => void;
}

const ES_UNA_CONSULTA_DEL_PORTAL = (clave: readonly unknown[]): boolean =>
  typeof clave[0] === "string" && clave[0].startsWith("portal-");

// Tope de un intento: vencido, el resultado es incierto y se ofrece reintentar
// con la misma clave, igual que con un fallo de red.
const TOPE_MS = 20_000;

/**
 * Arma el valor de `If-Match` desde la versión opaca leída (R9): si ya viene
 * citada la conserva; si viene cruda, la entrecomilla. La comparten el portal
 * del cliente y la pantalla Planificar para no divergir en el formato.
 */
export function entreComillas(version: string): string {
  return version.startsWith('"') && version.endsWith('"') ? version : `"${version}"`;
}

function nuevaClave(): string {
  const criptografia = globalThis.crypto;
  if (typeof criptografia?.randomUUID === "function") return criptografia.randomUUID();
  const bytes = new Uint8Array(16);
  criptografia.getRandomValues(bytes);
  bytes[6] = ((bytes[6] ?? 0) & 0x0f) | 0x40;
  bytes[8] = ((bytes[8] ?? 0) & 0x3f) | 0x80;
  const hex = [...bytes].map((b) => b.toString(16).padStart(2, "0")).join("");
  return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`;
}

const MENSAJE_SIN_REINTENTO = "No se pudo guardar. Revisa tu conexión e inténtalo de nuevo.";
const MENSAJE_CONFLICTO =
  "Alguien cambió estos datos mientras los editabas. Vuelve a cargarlos y revisa tus cambios.";
const MENSAJE_RECARGA = "No se pudieron recargar los datos. Tu captura se conserva.";

export interface ResultadoOperacionPortal {
  enviar: (
    metodo: MetodoPortal,
    ruta: RutaDeApi,
    cuerpo: object | null,
    version: string | undefined,
    mensajeExito: string,
  ) => Promise<boolean>;
  cancelar: () => void;
  limpiar: () => void;
  actualizar: () => Promise<boolean>;
  /**
   * Descarta el reintento pendiente, recarga los datos del portal y solo
   * entonces desbloquea los campos. Devuelve `false` si la recarga falló:
   * los campos siguen bloqueados hasta que una recarga ande.
   */
  seguirEditando: () => Promise<boolean>;
  /** Marca el conflicto de versión (R9) tras reconciliar una recarga (N2). */
  forzarConflicto: () => void;
  /** Hay un reintento en espera o una recarga pendiente: los campos van bloqueados. */
  reintentoPendiente: boolean;
  guardando: boolean;
  deshabilitado: boolean;
  /** La escritura está apagada (R42/R59): los botones de guardado van deshabilitados con su texto neutro. */
  soloLectura: boolean;
  fallo: FalloDeOperacion | null;
  exito: string | null;
  conflicto: boolean;
  reintentar: (() => Promise<boolean>) | null;
}

export function useOperacionPortal(api: ClienteApi): ResultadoOperacionPortal {
  const anunciar = useConfirmacion();
  const fase = useFase(api);
  const queryClient = useQueryClient();
  const ocupado = useRef(false);
  const controlador = useRef<AbortController | null>(null);
  const cancelado = useRef(false);
  const pendienteRef = useRef<OperacionPortal | null>(null);
  const [guardando, setGuardando] = useState(false);
  const [pendiente, setPendiente] = useState<OperacionPortal | null>(null);
  const [fallo, setFallo] = useState<FalloDeOperacion | null>(null);
  const [exito, setExito] = useState<string | null>(null);
  const [conflicto, setConflicto] = useState(false);
  const [esperandoRecarga, setEsperandoRecarga] = useState(false);

  const reintentoPendiente = !!pendiente || esperandoRecarga;
  const deshabilitado = fase.soloLectura || guardando || reintentoPendiente || conflicto;

  const invalidar = useCallback(async () => {
    await queryClient.invalidateQueries({
      predicate: ({ queryKey }) => ES_UNA_CONSULTA_DEL_PORTAL(queryKey),
    });
  }, [queryClient]);

  /** Recarga las consultas del portal; `false` si alguna quedó en error. */
  const recargarConsultas = useCallback(async (): Promise<boolean> => {
    try {
      await queryClient.refetchQueries({
        predicate: ({ queryKey }) => ES_UNA_CONSULTA_DEL_PORTAL(queryKey),
        type: "active",
      });
    } catch {
      // Se comprueba el estado de la caché abajo: refetchQueries no rechaza
      // por cada consulta fallida, y aquí importa saber si la recarga anduvo.
    }
    return !queryClient
      .getQueryCache()
      .findAll({ predicate: (consulta) => ES_UNA_CONSULTA_DEL_PORTAL(consulta.queryKey) })
      .some((consulta) => consulta.state.status === "error");
  }, [queryClient]);

  const actualizar = useCallback(async (): Promise<boolean> => {
    if (!(await recargarConsultas())) {
      setConflicto(true);
      setFallo({ estado: 409, codigo: "conflicto", mensaje: MENSAJE_RECARGA });
      return false;
    }
    setConflicto(false);
    setFallo(null);
    return true;
  }, [recargarConsultas]);

  const cerrarPendiente = useCallback((confirmada: boolean) => {
    const actual = pendienteRef.current;
    pendienteRef.current = null;
    setPendiente(null);
    actual?.resolver?.(confirmada);
    return confirmada;
  }, []);

  const seguirEditando = useCallback(async (): Promise<boolean> => {
    if (ocupado.current) return false;
    // El intento en espera se descarta: su promesa se resuelve en falso y el
    // siguiente `enviar` generará una clave de idempotencia nueva.
    cerrarPendiente(false);
    setEsperandoRecarga(true);
    setFallo(null);
    // El primer envío pudo haber llegado al servidor: no se permite otro
    // guardado hasta recargar los datos y ver el estado confirmado.
    if (!(await recargarConsultas())) {
      setFallo({ estado: 0, codigo: "sin_conexion", mensaje: MENSAJE_RECARGA });
      return false;
    }
    setEsperandoRecarga(false);
    setConflicto(false);
    setFallo(null);
    return true;
  }, [cerrarPendiente, recargarConsultas]);

  const procesar = useCallback(
    async (op: OperacionPortal): Promise<boolean> => {
      if (ocupado.current || fase.soloLectura) return false;
      ocupado.current = true;
      cancelado.current = false;
      const abortador = new AbortController();
      controlador.current = abortador;
      const tope = setTimeout(() => abortador.abort(), TOPE_MS);
      setGuardando(true);
      setFallo(null);
      setExito(null);
      setConflicto(false);
      const cabeceras: Record<string, string> = {
        "Idempotency-Key": op.clave,
      };
      // Un DELETE va sin cuerpo y sin Content-Type (contrato de la 15).
      if (op.cuerpo !== undefined) cabeceras["Content-Type"] = "application/json";
      if (op.version !== undefined) cabeceras["If-Match"] = entreComillas(op.version);
      const finalizar = (valor: boolean) => {
        clearTimeout(tope);
        controlador.current = null;
        ocupado.current = false;
        setGuardando(false);
        return valor;
      };
      try {
        const init: RequestInit = {
          method: op.metodo,
          headers: cabeceras,
          signal: abortador.signal,
          ...(op.cuerpo !== undefined ? { body: op.cuerpo } : {}),
        };
        await api(op.ruta, init);
        if (anunciar) anunciar(op.exito);
        else setExito(op.exito);
        cerrarPendiente(true);
        const resultado = finalizar(true);
        await invalidar().catch(() => undefined);
        return resultado;
      } catch (error) {
        if (cancelado.current) {
          cerrarPendiente(false);
          return finalizar(false);
        }
        const conocido = error instanceof ErrorDeApi;
        const codigo = conocido ? error.codigo : "sin_conexion";
        const mensaje = conocido && error.message ? error.message : MENSAJE_SIN_REINTENTO;
        if (conocido && error.estado === 409 && codigo === "conflicto") {
          setConflicto(true);
          setFallo({ estado: 409, codigo, mensaje: MENSAJE_CONFLICTO });
          cerrarPendiente(false);
          return finalizar(false);
        }
        const incierto =
          !conocido ||
          error.estado === 0 ||
          abortador.signal.aborted ||
          (error.estado >= 500 && codigo !== "solo_lectura");
        setFallo({
          estado: conocido ? error.estado : 0,
          codigo,
          mensaje: incierto && !conocido ? MENSAJE_SIN_REINTENTO : mensaje,
        });
        if (!incierto || codigo === "solo_lectura") {
          cerrarPendiente(false);
          return finalizar(false);
        }
        if (op.resolver) return finalizar(false);
        return new Promise<boolean>((resolver) => {
          const conResolver = { ...op, resolver };
          pendienteRef.current = conResolver;
          setPendiente(conResolver);
          finalizar(false);
        });
      }
    },
    [anunciar, api, cerrarPendiente, fase.soloLectura, invalidar],
  );

  const cancelar = useCallback(() => {
    cancelado.current = true;
    controlador.current?.abort();
    // Con un reintento en espera (sin intento en curso) no hay petición que
    // abortar: se resuelve ya el envío original y se libera la pantalla.
    if (!ocupado.current && pendienteRef.current) {
      setFallo(null);
      cerrarPendiente(false);
    }
    if (!ocupado.current) setEsperandoRecarga(false);
  }, [cerrarPendiente]);

  const forzarConflicto = useCallback(() => {
    setConflicto(true);
    setFallo({ estado: 409, codigo: "conflicto", mensaje: MENSAJE_CONFLICTO });
  }, []);

  const limpiar = useCallback(() => {
    setFallo(null);
    setExito(null);
    setConflicto(false);
    setEsperandoRecarga(false);
  }, []);

  const enviar = useCallback(
    (
      metodo: MetodoPortal,
      ruta: RutaDeApi,
      cuerpo: object | null,
      version: string | undefined,
      mensajeExito: string,
    ) => {
      if (deshabilitado) return Promise.resolve(false);
      if (metodo !== "POST" && !version) return Promise.resolve(false);
      return procesar({
        ruta,
        metodo,
        cuerpo: cuerpo === null ? undefined : JSON.stringify(cuerpo),
        version: metodo === "POST" ? undefined : version,
        clave: nuevaClave(),
        exito: mensajeExito,
      });
    },
    [deshabilitado, procesar],
  );

  const reintentar = pendiente ? () => procesar(pendiente) : null;

  return {
    enviar,
    cancelar,
    limpiar,
    actualizar,
    seguirEditando,
    forzarConflicto,
    reintentoPendiente,
    guardando,
    deshabilitado,
    soloLectura: fase.soloLectura,
    fallo,
    exito,
    conflicto,
    reintentar,
  };
}
