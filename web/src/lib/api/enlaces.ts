// enlace-publico-seguimiento (19, parte 3): carga y escrituras del enlace de
// un viaje sobre el cliente de la sesión, con el patrón de envíos de la 14/15:
// `Idempotency-Key` nueva por operación y reintento idéntico (mismos cuerpo y
// cabeceras) tras un fallo incierto; los campos quedan bloqueados mientras
// hay un reintento pendiente y «Seguir editando» descarta el intento y
// recarga antes de desbloquear. Los tipos son locales hasta que la parte 1
// publique el contrato generado.
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useCallback, useRef, useState } from "react";

import { ErrorDeApi, type ClienteApi, type RutaDeApi } from "../auth/api";
import { useConfirmacion } from "../ui/Toast";
import { useFase } from "./fase";

export interface EnlaceDeViaje {
  url: string;
  mostrar_mapa: boolean;
  mostrar_horarios: boolean;
  mostrar_operador: boolean;
  vence_el: string;
}

export type VigenciaEnlace = "24h" | "7d" | "30d";

export interface CuerpoEnlace {
  mostrar_mapa: boolean;
  mostrar_horarios: boolean;
  mostrar_operador: boolean;
  vigencia: VigenciaEnlace;
}

export interface FalloDeEnlace {
  estado: number;
  codigo: string;
  mensaje: string;
}

type MetodoEnlace = "POST" | "PATCH" | "DELETE";

interface OperacionEnlace {
  ruta: RutaDeApi;
  metodo: MetodoEnlace;
  cuerpo: string | undefined;
  clave: string;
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
  guardar: (cuerpo: CuerpoEnlace) => Promise<boolean>;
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
        const datos = await api<{ enlace: EnlaceDeViaje }>(`/api/v2/viajes/${viajeId}/enlaces`, {
          signal,
        });
        return datos.enlace;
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
      const cabeceras: Record<string, string> = {
        "Idempotency-Key": op.clave,
      };
      if (op.cuerpo !== undefined) cabeceras["Content-Type"] = "application/json";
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
        setFallo({
          estado: conocido ? error.estado : 0,
          codigo,
          mensaje:
            conocido && error.message && !incierto
              ? error.message
              : incierto
                ? op.mensajeRed
                : error.message,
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
    (metodo: MetodoEnlace, cuerpo: object | null, exito: string, mensajeRed: string) => {
      if (deshabilitado) return Promise.resolve(false);
      return procesar({
        ruta: `/api/v2/viajes/${viajeId}/enlaces`,
        metodo,
        cuerpo: cuerpo === null ? undefined : JSON.stringify(cuerpo),
        clave: nuevaClave(),
        exito,
        mensajeRed,
      });
    },
    [deshabilitado, procesar, viajeId],
  );

  const reintentar = pendiente ? () => procesar(pendiente) : null;

  return {
    enlace: consulta.data ?? null,
    cargandoEnlace: habilitado && consulta.isPending,
    errorEnlace: consulta.isError,
    reintentarCarga: () => void consulta.refetch(),
    crear: (cuerpo) =>
      enviar(
        "POST",
        cuerpo,
        "Enlace creado. Cópialo y compártelo por tu cuenta.",
        "No se pudo crear el enlace. Vuelve a intentarlo.",
      ),
    guardar: (cuerpo) =>
      enviar(
        "PATCH",
        cuerpo,
        "Cambios guardados en el enlace.",
        "No se pudo guardar el enlace. Vuelve a intentarlo.",
      ),
    desactivar: () =>
      enviar(
        "DELETE",
        null,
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
