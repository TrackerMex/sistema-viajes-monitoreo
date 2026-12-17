// enlace-publico-seguimiento (19, parte 3): carga y escrituras del enlace de
// un viaje sobre el cliente de la sesión, con el patrón de envíos de la 14/15:
// `Idempotency-Key` nueva por operación y reintento idéntico (mismos cuerpo y
// cabeceras) tras un fallo incierto; los campos quedan bloqueados mientras
// hay un reintento pendiente y «Seguir editando» descarta el intento y
// recarga antes de desbloquear. Los tipos son locales hasta que la parte 1
// publique el contrato generado.
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useCallback, useRef, useState } from "react";

import { ErrorDeApi, type ClienteApi } from "../auth/api";
import { useConfirmacion } from "../ui/Toast";
import { useFase } from "./fase";
import type { components } from "./tipos";

export type EnlaceDeViaje = components["schemas"]["EnlaceDelViaje"];
export type VigenciaEnlace = components["schemas"]["VigenciaDeEnlace"];
export type CuerpoEnlace = components["schemas"]["EnlaceNuevo"];
export type CambioEnlace = components["schemas"]["CambioDeEnlace"];

export interface FalloDeEnlace {
  estado: number;
  codigo: string;
  mensaje: string;
}

type MetodoEnlace = "POST" | "PATCH" | "DELETE";

interface OperacionEnlace {
  metodo: MetodoEnlace;
  clave: string;
  /** La MISMA operación tipada en cada reintento: mismos cuerpo y clave. */
  ejecutar: (signal: AbortSignal) => Promise<unknown>;
  exito: string;
  mensajeRed: string;
  resolver?: (confirmada: boolean) => void;
}

const TOPE_MS = 20_000;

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

const MENSAJE_RECARGA = "No se pudo recargar el enlace. Tu captura se conserva.";

export interface UsoEnlaceDeViaje {
  enlace: EnlaceDeViaje | null;
  cargandoEnlace: boolean;
  errorEnlace: boolean;
  reintentarCarga: () => void;
  crear: (cuerpo: CuerpoEnlace) => Promise<boolean>;
  guardar: (cambio: CambioEnlace) => Promise<boolean>;
  desactivar: () => Promise<boolean>;
  cancelar: () => void;
  seguirEditando: () => Promise<boolean>;
  reintentar: (() => Promise<boolean>) | null;
  reintentoPendiente: boolean;
  guardando: boolean;
  deshabilitado: boolean;
  soloLectura: boolean;
  fallo: FalloDeEnlace | null;
}

export function useEnlaceDeViaje(
  api: ClienteApi,
  viajeId: number,
  habilitado = true,
): UsoEnlaceDeViaje {
  const anunciar = useConfirmacion();
  const fase = useFase(api);
  const queryClient = useQueryClient();
  const ocupado = useRef(false);
  const controlador = useRef<AbortController | null>(null);
  const cancelado = useRef(false);
  const pendienteRef = useRef<OperacionEnlace | null>(null);
  const [guardando, setGuardando] = useState(false);
  const [pendiente, setPendiente] = useState<OperacionEnlace | null>(null);
  const [fallo, setFallo] = useState<FalloDeEnlace | null>(null);
  const [esperandoRecarga, setEsperandoRecarga] = useState(false);

  const consulta = useQuery({
    queryKey: ["enlace", viajeId],
    enabled: habilitado,
    retry: false,
    queryFn: async ({ signal }): Promise<EnlaceDeViaje | null> => {
      try {
        const { data } = await api.GET("/api/v2/viajes/{id}/enlaces", {
          params: { path: { id: viajeId } },
          signal,
        });
        return data?.enlace ?? null;
      } catch (error) {
        if (error instanceof ErrorDeApi && error.estado === 404) return null;
        throw error;
      }
    },
  });

  const reintentoPendiente = !!pendiente || esperandoRecarga;
  const deshabilitado = fase.soloLectura || guardando || reintentoPendiente;

  const invalidar = useCallback(async () => {
    await queryClient.invalidateQueries({ queryKey: ["enlace", viajeId] });
  }, [queryClient, viajeId]);

  const cerrarPendiente = useCallback((confirmada: boolean) => {
    const actual = pendienteRef.current;
    pendienteRef.current = null;
    setPendiente(null);
    actual?.resolver?.(confirmada);
    return confirmada;
  }, []);

  const procesar = useCallback(
    async (op: OperacionEnlace): Promise<boolean> => {
      if (ocupado.current || fase.soloLectura) return false;
      ocupado.current = true;
      cancelado.current = false;
      const abortador = new AbortController();
      controlador.current = abortador;
      const tope = setTimeout(() => abortador.abort(), TOPE_MS);
      setGuardando(true);
      setFallo(null);
      const finalizar = (valor: boolean) => {
        clearTimeout(tope);
        controlador.current = null;
        ocupado.current = false;
        setGuardando(false);
        return valor;
      };
      try {
        await op.ejecutar(abortador.signal);
        if (anunciar) anunciar(op.exito);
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
        const incierto =
          !conocido ||
          error.estado === 0 ||
          abortador.signal.aborted ||
          (error.estado >= 500 && codigo !== "solo_lectura");
        // Al guardar o desactivar, un 404/409 dice que el enlace ya no está
        // activo (R16): el texto de la API habla del viaje («No encontramos
        // ese viaje.») y no sirve aquí. Se vuelve a consultar para dejar de
        // ofrecer la URL anterior; si el viaje ya no existe, la consulta
        // también da 404 y el enlace deja de mostrarse igual.
        const yaNoActivo =
          conocido && op.metodo !== "POST" && (error.estado === 404 || error.estado === 409);
        setFallo({
          estado: conocido ? error.estado : 0,
          codigo,
          mensaje: yaNoActivo
            ? "Ese enlace ya no está activo."
            : conocido && error.message && !incierto
              ? error.message
              : incierto
                ? op.mensajeRed
                : error.message,
        });
        if (!incierto || codigo === "solo_lectura") {
          cerrarPendiente(false);
          const resultado = finalizar(false);
          if (yaNoActivo) await invalidar().catch(() => undefined);
          return resultado;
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
    if (!ocupado.current && pendienteRef.current) {
      setFallo(null);
      cerrarPendiente(false);
    }
    if (!ocupado.current) setEsperandoRecarga(false);
  }, [cerrarPendiente]);

  const seguirEditando = useCallback(async (): Promise<boolean> => {
    if (ocupado.current) return false;
    cerrarPendiente(false);
    setEsperandoRecarga(true);
    setFallo(null);
    try {
      await queryClient.refetchQueries({ queryKey: ["enlace", viajeId], type: "active" });
    } catch {
      // Se comprueba el estado de la caché abajo.
    }
    const estado = queryClient.getQueryState<EnlaceDeViaje | null>(["enlace", viajeId])?.status;
    if (estado === "error") {
      setFallo({ estado: 0, codigo: "sin_conexion", mensaje: MENSAJE_RECARGA });
      return false;
    }
    setEsperandoRecarga(false);
    setFallo(null);
    return true;
  }, [cerrarPendiente, queryClient, viajeId]);

  const enviar = useCallback(
    (
      ejecutar: (clave: string, signal: AbortSignal) => Promise<unknown>,
      metodo: MetodoEnlace,
      exito: string,
      mensajeRed: string,
    ) => {
      if (deshabilitado) return Promise.resolve(false);
      const clave = nuevaClave();
      return procesar({
        metodo,
        clave,
        ejecutar: (signal) => ejecutar(clave, signal),
        exito,
        mensajeRed,
      });
    },
    [deshabilitado, procesar],
  );

  const reintentar = pendiente ? () => procesar(pendiente) : null;

  return {
    enlace: consulta.data ?? null,
    cargandoEnlace: habilitado && consulta.isPending,
    errorEnlace: consulta.isError,
    reintentarCarga: () => void consulta.refetch(),
    crear: (cuerpo) =>
      enviar(
        (clave, signal) =>
          api.POST("/api/v2/viajes/{id}/enlaces", {
            params: { header: { "Idempotency-Key": clave }, path: { id: viajeId } },
            body: cuerpo,
            signal,
          }),
        "POST",
        "Enlace creado. Cópialo y compártelo por tu cuenta.",
        "No se pudo crear el enlace. Vuelve a intentarlo.",
      ),
    guardar: (cambio) =>
      enviar(
        (clave, signal) =>
          api.PATCH("/api/v2/viajes/{id}/enlaces", {
            params: { header: { "Idempotency-Key": clave }, path: { id: viajeId } },
            body: cambio,
            signal,
          }),
        "PATCH",
        "Cambios guardados en el enlace.",
        "No se pudo guardar el enlace. Vuelve a intentarlo.",
      ),
    desactivar: () =>
      enviar(
        (_clave, signal) =>
          api.DELETE("/api/v2/viajes/{id}/enlaces", {
            params: { path: { id: viajeId } },
            signal,
          }),
        "DELETE",
        "Enlace desactivado.",
        "No se pudo desactivar el enlace. Vuelve a intentarlo.",
      ),
    cancelar,
    seguirEditando,
    reintentar,
    reintentoPendiente,
    guardando,
    deshabilitado,
    soloLectura: fase.soloLectura,
    fallo,
  };
}
