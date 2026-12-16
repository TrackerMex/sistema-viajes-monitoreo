// Escritura de monitoreo de tracker (migracion-escritura-monitoreo, R7 y
// R34-R39): un solo envío guardado por operación sobre los endpoints
// tipados del contrato, con `If-Match` de la versión leída (requerida) e
// `Idempotency-Key` por operación. El padre aporta la fase (`useFase`) y
// deshabilita los formularios en convivencia (R34); este hook no lee la
// fase ni decide permisos.
//
// Resultados:
// - Confirmado: invalida las consultas afectadas (todas menos la fase y la
//   sesión) y anuncia el éxito (R38). Si esa actualización posterior falla,
//   el envío NO se repite: `actualizar()` reintenta solo la consulta.
// - 409 `conflicto`: marca `conflicto`, avisa recargar y no ofrece
//   reintentar el envío (R37). `actualizar()` recarga y limpia el aviso.
// - Fallo de red (estado 0) o 5xx: el resultado se desconoce, así que
//   `reintentar` reenvía exactamente la misma operación con la misma clave
//   de idempotencia (R7/R37); un reintento concurrente se bloquea igual que
//   un segundo `guardar` (R36). Los demás errores son definitivos y muestran
//   el mensaje de la API junto al formulario.
import { useQueryClient } from "@tanstack/react-query";
import { useCallback, useRef, useState } from "react";

import { ErrorDeApi, type ClienteApi } from "../auth/api";
import { useConfirmacion } from "../ui/Toast";
import { CLAVE_FASE } from "./fase";
import type { components } from "./tipos";

export type AccionMonitoreo =
  | "seguimiento"
  | "gps"
  | "estadoTramo"
  | "estadoViaje"
  | "notas"
  | "reaperturas";

export interface ResultadoGuardarMonitoreo {
  guardar: (accion: AccionMonitoreo, cuerpo: Record<string, unknown>) => Promise<boolean>;
  guardando: boolean;
  error: string | null;
  exito: string | null;
  conflicto: boolean;
  actualizar: () => void;
  reintentar: (() => Promise<boolean>) | null;
}

const MENSAJE_CONFLICTO = "El viaje cambió. Revisa los datos antes de guardar.";
const MENSAJE_SIN_REINTENTO = "No se pudo guardar. Revisa tu conexión e inténtalo de nuevo.";

const EXITOS: Record<AccionMonitoreo, string> = {
  seguimiento: "Seguimiento guardado en la bitácora del viaje.",
  gps: "Validación GPS guardada en la bitácora del viaje.",
  estadoTramo: "Estado del tramo guardado en la bitácora del viaje.",
  estadoViaje: "Estado del viaje guardado en la bitácora del viaje.",
  notas: "Nota guardada en la bitácora del viaje.",
  reaperturas: "Viaje reabierto. Quedó registrado en la bitácora del viaje.",
};

/** Acciones cuyo destino es un tramo del viaje (design §4, T). */
const DE_TRAMO: ReadonlySet<AccionMonitoreo> = new Set(["seguimiento", "gps", "estadoTramo"]);

/** Cabeceras requeridas por el contrato en toda escritura (R7). */
interface CabecerasDeEscritura {
  "Idempotency-Key": string;
  "If-Match": string;
}

// El cuerpo llega como mapa abierto porque la firma de `guardar` es común a
// todas las acciones; el tipo concreto de cada operación se fija solo en el
// punto de envío, contra el esquema de esa ruta en el contrato.
type CuerpoDe<T> = Record<string, unknown> & T;

async function enviarDeViaje(
  api: ClienteApi,
  accion: Exclude<AccionMonitoreo, "seguimiento" | "gps" | "estadoTramo">,
  viajeId: number,
  cuerpo: Record<string, unknown>,
  cabeceras: CabecerasDeEscritura,
) {
  switch (accion) {
    case "estadoViaje":
      return api.PUT("/api/v2/viajes/{id}/estado", {
        params: { header: cabeceras, path: { id: viajeId } },
        body: cuerpo as CuerpoDe<components["schemas"]["EstadoDelViaje"]>,
      });
    case "notas":
      return api.POST("/api/v2/viajes/{id}/notas", {
        params: { header: cabeceras, path: { id: viajeId } },
        body: cuerpo as CuerpoDe<components["schemas"]["NotaNueva"]>,
      });
    case "reaperturas":
      return api.POST("/api/v2/viajes/{id}/reaperturas", {
        params: { header: cabeceras, path: { id: viajeId } },
        body: cuerpo as CuerpoDe<components["schemas"]["Reapertura"]>,
      });
  }
}

async function enviarDeTramo(
  api: ClienteApi,
  accion: "seguimiento" | "gps" | "estadoTramo",
  viajeId: number,
  tramoId: number,
  cuerpo: Record<string, unknown>,
  cabeceras: CabecerasDeEscritura,
) {
  switch (accion) {
    case "seguimiento":
      return api.PATCH("/api/v2/viajes/{id}/tramos/{tramo_id}/seguimiento", {
        params: { header: cabeceras, path: { id: viajeId, tramo_id: tramoId } },
        body: cuerpo as CuerpoDe<components["schemas"]["CapturaReal"]>,
      });
    case "gps":
      return api.PUT("/api/v2/viajes/{id}/tramos/{tramo_id}/gps", {
        params: { header: cabeceras, path: { id: viajeId, tramo_id: tramoId } },
        body: cuerpo as CuerpoDe<components["schemas"]["ValidacionGps"]>,
      });
    case "estadoTramo":
      return api.PUT("/api/v2/viajes/{id}/tramos/{tramo_id}/estado", {
        params: { header: cabeceras, path: { id: viajeId, tramo_id: tramoId } },
        body: cuerpo as CuerpoDe<components["schemas"]["EstadoDelTramo"]>,
      });
  }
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

function entreComillas(version: string): string {
  return version.startsWith('"') && version.endsWith('"') ? version : `"${version}"`;
}

/** Envío pendiente de reintento: misma operación, cuerpo y clave (R7). */
interface Pendiente {
  accion: AccionMonitoreo;
  cuerpo: Record<string, unknown>;
  clave: string;
  resolver?: (confirmada: boolean) => void;
  version: string;
  tramoId: number | undefined;
}

export function useGuardarMonitoreo(
  api: ClienteApi,
  viajeId: number,
  version: string | undefined,
  tramoId: number | undefined,
): ResultadoGuardarMonitoreo {
  const anunciar = useConfirmacion();
  const queryClient = useQueryClient();
  const [guardando, setGuardando] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [exito, setExito] = useState<string | null>(null);
  const [conflicto, setConflicto] = useState(false);
  const [pendiente, setPendiente] = useState<Pendiente | null>(null);
  const enCurso = useRef(false);

  // Todas las consultas afectadas menos la fase (CLAVE_FASE) y la sesión
  // (["sesion"], ver lib/auth/sesion.ts). Un GET posterior que falle no
  // tumba el envío ya confirmado; se reintenta con `actualizar()` (R38).
  const invalidar = useCallback(async () => {
    try {
      await queryClient.invalidateQueries({
        predicate: (consulta) =>
          consulta.queryKey[0] !== CLAVE_FASE[0] && consulta.queryKey[0] !== "sesion",
      });
    } catch {
      // La consulta afectada conserva su estado de error; el padre puede
      // reintentar solo la consulta con `actualizar()`.
    }
  }, [queryClient]);

  const actualizar = useCallback(() => {
    setConflicto(false);
    setError(null);
    void invalidar();
  }, [invalidar]);

  const ejecutar = useCallback(
    async (pendienteAReintentar: Pendiente): Promise<boolean> => {
      // También bloquea el reintento concurrente: un solo envío en curso.
      if (enCurso.current) return false;
      enCurso.current = true;
      setGuardando(true);
      setError(null);
      setExito(null);
      setConflicto(false);
      const finalizar = (confirmada: boolean) => {
        setPendiente(null);
        pendienteAReintentar.resolver?.(confirmada);
        return confirmada;
      };
      const cabeceras: CabecerasDeEscritura = {
        "Idempotency-Key": pendienteAReintentar.clave,
        "If-Match": entreComillas(pendienteAReintentar.version),
      };
      try {
        let respuesta: { error?: unknown };
        if (DE_TRAMO.has(pendienteAReintentar.accion)) {
          const idTramo = pendienteAReintentar.tramoId;
          if (idTramo === undefined) {
            setError("Falta el tramo: recarga el viaje e inténtalo de nuevo.");
            return finalizar(false);
          }
          respuesta = await enviarDeTramo(
            api,
            pendienteAReintentar.accion as "seguimiento" | "gps" | "estadoTramo",
            viajeId,
            idTramo,
            pendienteAReintentar.cuerpo,
            cabeceras,
          );
        } else {
          respuesta = await enviarDeViaje(
            api,
            pendienteAReintentar.accion as Exclude<
              AccionMonitoreo,
              "seguimiento" | "gps" | "estadoTramo"
            >,
            viajeId,
            pendienteAReintentar.cuerpo,
            cabeceras,
          );
        }
        if (respuesta?.error !== undefined) {
          setError(MENSAJE_SIN_REINTENTO);
          return finalizar(false);
        }
        const mensaje = EXITOS[pendienteAReintentar.accion];
        if (anunciar) anunciar(mensaje);
        else setExito(mensaje);
        await invalidar();
        return finalizar(true);
      } catch (fallo) {
        if (fallo instanceof ErrorDeApi && fallo.estado === 409) {
          setConflicto(true);
          setError(MENSAJE_CONFLICTO);
          return finalizar(false);
        }
        const reintentable =
          fallo instanceof ErrorDeApi
            ? fallo.codigo !== "solo_lectura" && (fallo.estado === 0 || fallo.estado >= 500)
            : true;
        setError(
          fallo instanceof ErrorDeApi && fallo.message ? fallo.message : MENSAJE_SIN_REINTENTO,
        );
        if (!reintentable) return finalizar(false);
        // El diálogo espera la confirmación del envío original para limpiar
        // el borrador y volver a la primera página, incluso tras varios intentos.
        if (pendienteAReintentar.resolver) return false;
        return new Promise<boolean>((resolver) => {
          setPendiente({ ...pendienteAReintentar, resolver });
        });
      } finally {
        enCurso.current = false;
        setGuardando(false);
      }
    },
    [api, invalidar, viajeId, anunciar],
  );

  const guardar = useCallback(
    async (accion: AccionMonitoreo, cuerpo: Record<string, unknown>): Promise<boolean> => {
      if (enCurso.current || pendiente) return false;
      if (DE_TRAMO.has(accion) && tramoId === undefined) {
        setError("Falta el tramo: recarga el viaje e inténtalo de nuevo.");
        setExito(null);
        return false;
      }
      if (version === undefined) {
        setError("Falta la versión del viaje: recarga el viaje e inténtalo de nuevo.");
        setExito(null);
        return false;
      }
      return ejecutar({ accion, cuerpo, clave: nuevaClave(), version, tramoId });
    },
    [ejecutar, pendiente, tramoId, version],
  );

  const reintentar = pendiente ? () => ejecutar(pendiente) : null;

  return { guardar, guardando, error, exito, conflicto, actualizar, reintentar };
}
