// Cliente de importar e informes (16, parte 3 web). Los tipos son los
// generados del contrato publicado por la parte 1 (`contrato-listo.md`):
// las pantallas reciben el `ClienteApi` de la sesión sin casts. Lo único que
// aún no trae el contrato generado es `vista_informe` en `GET /api/v2/viajes`
// (lo agrega la parte 2 en la v2): `consultarPeriodo` y `descargarPeriodo`
// conservan un cast acotado y comentado hasta que esa versión se publique.
import type { ClienteApi } from "../auth/api";
import type { components } from "./tipos";

export type { ClienteApi };
/** Nombre histórico del cliente en esta feature; es el de la sesión. */
export type ClienteDeImportaciones = ClienteApi;

export type PlantillaImportacion = components["schemas"]["PlantillaDeImportacion"];
export type RespuestaPlantillas = components["schemas"]["ListaDePlantillas"];
export type HojaDetectada = components["schemas"]["HojaDetectada"];
export type RespuestaInspeccion = components["schemas"]["HojasDelArchivo"];
export type DiagnosticoFila = components["schemas"]["DiagnosticoDeFila"];
export type FilaPrevia = components["schemas"]["FilaDeVistaPrevia"];
export type TotalesPrevia = components["schemas"]["TotalesDeVistaPrevia"];
export type VistaPrevia = components["schemas"]["VistaPreviaDeImportacion"];
export type ConfirmacionImportacion = components["schemas"]["ImportacionConfirmada"];
export type IndicadoresInforme = components["schemas"]["IndicadoresDeInforme"];
export type TipoDeIncidencia = components["schemas"]["IncidenciasPorTipo"];
export type ValidacionGpsPublica = components["schemas"]["ValidacionGpsDeInforme"];
export type FilaInforme = components["schemas"]["FilaDeInforme"];
export type InformeDePeriodo = components["schemas"]["InformeDePeriodo"];
export type ResumenInformeGuardado = components["schemas"]["ResumenDeInforme"];
export type DetalleInformeGuardado = components["schemas"]["InformeGuardado"];
export type RespuestaInformes = components["schemas"]["ListaDeInformes"];
export type InformeNuevo = components["schemas"]["InformeNuevo"];

/** Envoltura de `GET /viajes?vista_informe=` (la v2 la nombra en el contrato). */
export interface RespuestaInformePeriodo {
  informe: InformeDePeriodo;
  solo_lectura?: boolean;
}

export function nuevaClave(): string {
  return globalThis.crypto.randomUUID();
}

/** La versión de la API ya viene entrecomillada o se entrecomilla aquí (`If-Match`). */
export function versionConComillas(version: string): string {
  return version.startsWith('"') ? version : `"${version}"`;
}

export async function listarPlantillas(
  api: ClienteApi,
  clienteId: number,
  signal?: AbortSignal,
): Promise<RespuestaPlantillas> {
  const { data } = await api.GET("/api/v2/importaciones/plantillas", {
    params: { query: { cliente: clienteId } },
    ...(signal ? { signal } : {}),
  });
  return data ?? { plantillas: [], solo_lectura: false };
}

export async function guardarPlantilla(
  api: ClienteApi,
  cuerpo: components["schemas"]["PlantillaNueva"],
  clave: string,
  version?: string | undefined,
): Promise<PlantillaImportacion> {
  const { data } = await api.PUT("/api/v2/importaciones/plantillas", {
    params: {
      header: {
        "Idempotency-Key": clave,
        ...(version ? { "If-Match": versionConComillas(version) } : {}),
      },
    },
    body: cuerpo,
  });
  return data as PlantillaImportacion;
}

// `openapi-fetch` envía tal cual un cuerpo FormData (así lo resuelve su
// serializador); el tipo generado describe las partes, no el FormData, y por
// eso el cuerpo se nombra con un cast acotado a la forma de las partes.
type PartesDeArchivo = components["schemas"]["ArchivoPorInspeccionar"];
type PartesParaImportar = components["schemas"]["ArchivoPorImportar"];

export async function inspeccionarArchivo(
  api: ClienteApi,
  formulario: FormData,
): Promise<RespuestaInspeccion> {
  const { data } = await api.POST("/api/v2/importaciones/hojas", {
    body: formulario as unknown as PartesDeArchivo,
  });
  return data ?? { hojas: [], solo_lectura: false };
}

export async function crearVistaPrevia(
  api: ClienteApi,
  formulario: FormData,
  clave: string,
): Promise<VistaPrevia> {
  const { data } = await api.POST("/api/v2/importaciones/vistas-previas", {
    params: { header: { "Idempotency-Key": clave } },
    body: formulario as unknown as PartesParaImportar,
  });
  return data as VistaPrevia;
}

// La confirmación reenvía el mismo multipart (archivo y opciones): el
// servidor no guarda el libro entre la vista previa y la confirmación.
export async function confirmarVistaPrevia(
  api: ClienteApi,
  loteId: number,
  clave: string,
  version: string,
  formulario: FormData,
): Promise<ConfirmacionImportacion> {
  const { data } = await api.POST("/api/v2/importaciones/vistas-previas/{id}/confirmaciones", {
    params: {
      header: {
        "Idempotency-Key": clave,
        "If-Match": versionConComillas(version),
      },
      path: { id: loteId },
    },
    body: formulario as unknown as PartesParaImportar,
  });
  return data as ConfirmacionImportacion;
}

export async function descargarErroresCsv(api: ClienteApi, loteId: number): Promise<Blob> {
  const { data } = await api.GET("/api/v2/importaciones/lotes/{id}/errores.csv", {
    params: { path: { id: loteId } },
    parseAs: "blob",
  });
  return data as unknown as Blob;
}

export interface FiltrosDePeriodo {
  desde: string;
  hasta: string;
  clientes?: number | undefined;
  unidad?: number | undefined;
  estado?: string | undefined;
  categoria?: string | undefined;
  paginaDetalle?: number | undefined;
  limiteDetalle?: number | undefined;
}

export async function consultarPeriodo(
  api: ClienteApi,
  vista: "kpis" | "ejecutivo",
  filtros: FiltrosDePeriodo,
  signal?: AbortSignal,
): Promise<RespuestaInformePeriodo> {
  const { data } = await api.GET("/api/v2/viajes", {
    params: {
      query: {
        vista_informe: vista,
        desde: filtros.desde,
        hasta: filtros.hasta,
        ...(filtros.clientes ? { clientes: String(filtros.clientes) } : {}),
        ...(filtros.unidad ? { unidad: filtros.unidad } : {}),
        ...(filtros.estado
          ? { estado: filtros.estado as "planificado" | "en_curso" | "completado" | "cancelado" }
          : {}),
        ...(filtros.categoria ? { categoria: filtros.categoria } : {}),
        pagina_detalle: filtros.paginaDetalle ?? 1,
        limite_detalle: filtros.limiteDetalle ?? 25,
      },
    },
    ...(signal ? { signal } : {}),
  });
  if (!data?.informe) throw new Error("Respuesta del periodo incompleta.");
  return { informe: data.informe };
}

export async function listarInformes(
  api: ClienteApi,
  filtros: { clientes?: number | undefined; pagina?: number; limite?: number },
  signal?: AbortSignal,
): Promise<RespuestaInformes> {
  const { data } = await api.GET("/api/v2/informes", {
    params: {
      query: {
        ...(filtros.clientes ? { clientes: String(filtros.clientes) } : {}),
        pagina: filtros.pagina ?? 1,
        limite: filtros.limite ?? 25,
      },
    },
    ...(signal ? { signal } : {}),
  });
  return data ?? { informes: [], total: 0, pagina: 1, limite: 25, solo_lectura: false };
}

export async function obtenerInforme(
  api: ClienteApi,
  id: number,
  signal?: AbortSignal,
): Promise<DetalleInformeGuardado> {
  const { data } = await api.GET("/api/v2/informes/{id}", {
    params: { path: { id } },
    ...(signal ? { signal } : {}),
  });
  return data as DetalleInformeGuardado;
}

export async function guardarInforme(
  api: ClienteApi,
  cuerpo: InformeNuevo,
  clave: string,
): Promise<ResumenInformeGuardado> {
  const { data } = await api.POST("/api/v2/informes", {
    params: { header: { "Idempotency-Key": clave } },
    body: cuerpo,
  });
  return data as ResumenInformeGuardado;
}

/** Reemplaza la copia guardada con la versión que se leyó (`If-Match`). */
export async function reemplazarInforme(
  api: ClienteApi,
  id: number,
  cuerpo: InformeNuevo,
  clave: string,
  version: string,
): Promise<ResumenInformeGuardado> {
  const { data } = await api.PUT("/api/v2/informes/{id}", {
    params: {
      header: {
        "Idempotency-Key": clave,
        "If-Match": versionConComillas(version),
      },
      path: { id },
    },
    body: cuerpo,
  });
  return data as ResumenInformeGuardado;
}

export async function retirarInforme(
  api: ClienteApi,
  id: number,
  clave: string,
  version: string,
): Promise<void> {
  await api.DELETE("/api/v2/informes/{id}", {
    params: {
      header: {
        "Idempotency-Key": clave,
        "If-Match": versionConComillas(version),
      },
      path: { id },
    },
  });
}

export async function descargarInforme(
  api: ClienteApi,
  id: number,
  formato: "pdf" | "csv",
): Promise<Blob> {
  const { data } =
    formato === "pdf"
      ? await api.GET("/api/v2/informes/{id}/pdf", {
          params: { path: { id } },
          parseAs: "blob",
        })
      : await api.GET("/api/v2/informes/{id}/csv", {
          params: { path: { id } },
          parseAs: "blob",
        });
  return data as unknown as Blob;
}

export async function descargarPeriodo(
  api: ClienteApi,
  vista: "kpis" | "ejecutivo",
  filtros: FiltrosDePeriodo,
  formato: "pdf" | "csv",
  versionConsulta: string,
): Promise<Blob> {
  const { data } = await api.GET("/api/v2/viajes", {
    params: {
      query: {
        vista_informe: vista,
        formato,
        desde: filtros.desde,
        hasta: filtros.hasta,
        ...(filtros.clientes ? { clientes: String(filtros.clientes) } : {}),
        ...(filtros.unidad ? { unidad: filtros.unidad } : {}),
        ...(filtros.estado
          ? { estado: filtros.estado as "planificado" | "en_curso" | "completado" | "cancelado" }
          : {}),
      },
      header: { "If-Match": versionConComillas(versionConsulta) },
    },
    parseAs: "blob",
  });
  return data as unknown as Blob;
}
