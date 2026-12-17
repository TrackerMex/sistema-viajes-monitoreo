// Importar un libro de Excel a programación (16, R29, R31–R35 y R6 web):
// cliente, archivo y hoja, correspondencias y plantilla, filtro de fecha,
// «Validar archivo», vista previa con diagnósticos por fila y campo, y
// confirmación en diálogo. Solo admin; con la fase apagada los envíos quedan
// deshabilitados y lo capturado se conserva.
import { QueryClientContext } from "@tanstack/react-query";
import { useContext, useEffect, useRef, useState } from "react";
import { z } from "zod";

import { ErrorDeApi, type ClienteApi } from "../auth/api";
import { invalidarConsultasOperativas } from "../api/operacion";
import {
  confirmarVistaPrevia,
  crearVistaPrevia,
  descargarErroresCsv,
  guardarPlantilla,
  inspeccionarArchivo,
  listarPlantillas,
  nuevaClave,
  type ConfirmacionImportacion,
  type DiagnosticoFila,
  type HojaDetectada,
  type PlantillaImportacion,
  type VistaPrevia,
} from "../api/importaciones";
import { conConteo } from "../dominio/concordancia";
import { hoyEnCdmx } from "../dominio/fechas";
import { Aviso } from "./Aviso";
import { Boton } from "./Boton";
import { Campo } from "./Campo";
import { Dialogo } from "./Dialogo";
import { EnlaceBoton } from "./EnlaceBoton";
import { Esqueleto } from "./Esqueleto";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "./shadcn/table";
import { Tarjeta } from "./Tarjeta";
import { useConfirmacion } from "./Toast";
import { Vacio } from "./Vacio";

const DESTINOS = [
  { destino: "folio", etiqueta: "Folio", obligatorio: true },
  { destino: "unidad", etiqueta: "Unidad (económico)", obligatorio: true },
  { destino: "placas", etiqueta: "Placas", obligatorio: false },
  { destino: "id_equipos", etiqueta: "Equipos", obligatorio: false },
  { destino: "operador", etiqueta: "Operador", obligatorio: true },
  { destino: "telefono", etiqueta: "Teléfono", obligatorio: false },
  { destino: "fecha_inicio", etiqueta: "Fecha de inicio", obligatorio: true },
  { destino: "fecha_fin", etiqueta: "Fecha fin", obligatorio: false },
  { destino: "tramo_numero", etiqueta: "Número de tramo", obligatorio: false },
  { destino: "ruta", etiqueta: "Ruta", obligatorio: false },
  { destino: "origen", etiqueta: "Origen", obligatorio: true },
  { destino: "lugar_carga", etiqueta: "Lugar de carga", obligatorio: false },
  { destino: "destino", etiqueta: "Destino", obligatorio: true },
  { destino: "salida_patio", etiqueta: "Salida de patio", obligatorio: true },
  { destino: "cita_carga", etiqueta: "Cita de carga", obligatorio: true },
  { destino: "salida_carga", etiqueta: "Salida de carga", obligatorio: true },
  { destino: "descarga_programada", etiqueta: "Descarga", obligatorio: true },
  { destino: "requiere_regreso_origen", etiqueta: "Requiere regreso a origen", obligatorio: false },
  { destino: "instrucciones", etiqueta: "Instrucciones para el operador", obligatorio: false },
] as const;

const ALIAS: Record<string, string[]> = {
  folio: ["folio"],
  unidad: ["unidad", "económico", "economico"],
  placas: ["placas"],
  id_equipos: ["equipos", "id_equipos", "equipo"],
  operador: ["operador"],
  telefono: ["teléfono", "telefono"],
  fecha_inicio: ["fecha", "fecha_inicio", "fecha de inicio"],
  fecha_fin: ["fecha_fin", "fecha fin"],
  tramo_numero: ["tramo", "número de tramo", "numero de tramo", "tramo_numero"],
  ruta: ["ruta"],
  origen: ["origen"],
  lugar_carga: ["lugar de carga"],
  destino: ["destino"],
  salida_patio: ["salida de patio", "salida_patio"],
  cita_carga: ["cita de carga", "cita_carga"],
  salida_carga: ["salida de carga", "salida_carga"],
  descarga_programada: ["descarga", "descarga_programada"],
  requiere_regreso_origen: ["requiere regreso", "regreso"],
  instrucciones: ["instrucciones", "instrucciones para el operador"],
};

const esquemaOpciones = z.object({
  clienteId: z.number().int().positive("Elige un cliente."),
  mapeo: z.record(z.string(), z.string()),
});

function letraColumna(numero: number): string {
  let n = numero;
  let letra = "";
  while (n > 0) {
    const resto = (n - 1) % 26;
    letra = String.fromCharCode(65 + resto) + letra;
    n = Math.floor((n - 1) / 26);
  }
  return letra;
}

interface PropuestaDeMapeo {
  mapeo: Record<string, string>;
  columnas: Record<string, number>;
}

function mapeoAutomaticoHoja(hoja: HojaDetectada): PropuestaDeMapeo {
  // La sugerencia del servidor (`columnas[].destino`) manda; la detección
  // local por alias cubre lo que el servidor no sugirió (contrato-listo §5).
  const mapeo: Record<string, string> = {};
  const columnas: Record<string, number> = {};
  for (const columna of hoja.columnas ?? []) {
    if (columna.destino) {
      mapeo[columna.destino] = columna.encabezado;
      columnas[columna.destino] = columna.columna;
    }
  }
  const porNombre = new Map(hoja.encabezados.map((e) => [e.trim().toLowerCase(), e]));
  for (const { destino } of DESTINOS) {
    if (mapeo[destino]) continue;
    const alias = ALIAS[destino] ?? [];
    const hallado = alias.map((a) => porNombre.get(a)).find(Boolean);
    if (hallado) {
      mapeo[destino] = hallado;
      columnas[destino] = hoja.encabezados.indexOf(hallado) + 1;
    }
  }
  return { mapeo, columnas };
}

function primerasColumnas(
  mapeo: Record<string, string>,
  encabezados: readonly string[],
): Record<string, number> {
  const columnas: Record<string, number> = {};
  for (const [destino, encabezado] of Object.entries(mapeo)) {
    const indice = encabezados.indexOf(encabezado);
    if (indice >= 0) columnas[destino] = indice + 1;
  }
  return columnas;
}

export interface PropsDeImportarExcel {
  api: ClienteApi;
  rol: string;
  clientes: readonly { id: number; nombre: string }[];
  /** Fase apagada o desconocida: ningún envío pasa (R31). */
  soloLectura?: boolean | undefined;
}

export function ImportarExcel({ api, rol, clientes, soloLectura = false }: PropsDeImportarExcel) {
  const anunciar = useConfirmacion();
  const [clienteId, setClienteId] = useState<number | "">(clientes[0]?.id ?? "");
  const queryClient = useContext(QueryClientContext);
  const [archivo, setArchivo] = useState<File | null>(null);
  const [errorArchivo, setErrorArchivo] = useState<string | undefined>(undefined);
  const [hojas, setHojas] = useState<HojaDetectada[]>([]);
  const [hoja, setHoja] = useState("");
  const [plantillas, setPlantillas] = useState<PlantillaImportacion[]>([]);
  const [plantillaId, setPlantillaId] = useState("");
  const [nombrePlantilla, setNombrePlantilla] = useState("");
  const [mapeo, setMapeo] = useState<Record<string, string>>({});
  const [columnasElegidas, setColumnasElegidas] = useState<Record<string, number>>({});
  const [mostrarOpcionales, setMostrarOpcionales] = useState(false);
  const [modoFiltro, setModoFiltro] = useState<"solo_fecha" | "toda_la_hoja">("solo_fecha");
  const [fechaFiltro, setFechaFiltro] = useState(() => hoyEnCdmx());
  const [previa, setPrevia] = useState<VistaPrevia | null>(null);
  const [filtroDiagnosticos, setFiltroDiagnosticos] = useState("todos");
  const [diagnosticosAMostrar, setDiagnosticosAMostrar] = useState(10);
  const [confirmando, setConfirmando] = useState(false);
  const [confirmada, setConfirmada] = useState<ConfirmacionImportacion | null>(null);
  const [fallo, setFallo] = useState<string | null>(null);
  const [pendiente, setPendiente] = useState<(() => Promise<void>) | null>(null);
  const [guardando, setGuardando] = useState(false);
  const [validandoPrevia, setValidandoPrevia] = useState(false);
  const [falloRefresco, setFalloRefresco] = useState<number | null>(null);
  const [sinPermiso, setSinPermiso] = useState(false);
  const entradaArchivoRef = useRef<HTMLInputElement | null>(null);
  const cancelarConfirmacionRef = useRef<HTMLButtonElement | null>(null);
  // El botón que abrió la confirmación y el encabezado de la vista previa:
  // al cerrar, el foco vuelve a aquél; si ya no está, al encabezado (R39).
  const botonConfirmarRef = useRef<HTMLButtonElement | null>(null);
  const tituloPreviaRef = useRef<HTMLHeadingElement | null>(null);
  const estabaConfirmandoRef = useRef(false);
  const claveRef = useRef<string | null>(null);
  // Una respuesta vieja (de un cliente, archivo u opciones que ya no son los
  // vigentes) se descarta siempre: cada invalidación sube la secuencia y cada
  // petición la captura al salir (H2, una sola regla para toda la pantalla).
  const secuenciaRef = useRef(0);
  const [falloConfirmacion, setFalloConfirmacion] = useState<string | null>(null);
  const [pendienteConfirmacion, setPendienteConfirmacion] = useState(false);
  const claveConfirmacionRef = useRef<{ loteId: number; clave: string } | null>(null);

  useEffect(() => {
    if (confirmando) {
      estabaConfirmandoRef.current = true;
      cancelarConfirmacionRef.current?.focus();
      return;
    }
    if (!estabaConfirmandoRef.current) return;
    estabaConfirmandoRef.current = false;
    const abridor = botonConfirmarRef.current;
    const destino = abridor && document.contains(abridor) ? abridor : tituloPreviaRef.current;
    destino?.focus();
  }, [confirmando]);

  useEffect(() => {
    if (typeof clienteId !== "number") return;
    const controlador = new AbortController();
    void listarPlantillas(api, clienteId, controlador.signal)
      .then((respuesta) => setPlantillas(respuesta.plantillas))
      .catch(() => setPlantillas([]));
    return () => controlador.abort();
  }, [api, clienteId]);

  const bloqueado = soloLectura || pendiente !== null;
  const encabezadosDeHoja = hojas.find((h) => h.nombre === hoja)?.encabezados ?? [];
  const diagnosticos = previa
    ? [
        ...previa.diagnosticos,
        ...previa.filas.flatMap((f) => f.diagnosticos.map((d) => ({ ...d, fila: d.fila }))),
      ]
    : [];
  const diagnosticosVisibles = diagnosticos.filter((d) =>
    filtroDiagnosticos === "todos"
      ? true
      : filtroDiagnosticos === "errores"
        ? d.gravedad === "error"
        : d.gravedad !== "error",
  );

  const limpiarPorSinPermiso = () => {
    secuenciaRef.current++;
    claveConfirmacionRef.current = null;
    setArchivo(null);
    if (entradaArchivoRef.current) entradaArchivoRef.current.value = "";
    setHojas([]);
    setHoja("");
    setMapeo({});
    setColumnasElegidas({});
    setPlantillaId("");
    setPlantillas([]);
    setPrevia(null);
    setConfirmada(null);
    setConfirmando(false);
    setPendiente(null);
    setPendienteConfirmacion(false);
    setFallo(null);
    setFalloConfirmacion(null);
    setFalloRefresco(null);
    queryClient?.removeQueries({
      predicate: ({ queryKey: k }) => k[0] !== "fase" && k[0] !== "sesion",
    });
    setSinPermiso(true);
  };

  const refrescarCatalogo = async (idCliente: number) => {
    setFalloRefresco(null);
    try {
      if (queryClient) {
        await invalidarConsultasOperativas(queryClient);
      }
      const respuesta = await listarPlantillas(api, idCliente);
      setPlantillas(respuesta.plantillas);
    } catch (error) {
      if (error instanceof ErrorDeApi && error.estado === 403) {
        limpiarPorSinPermiso();
        return;
      }
      setFalloRefresco(idCliente);
    }
  };

  const invalidarPrevia = () => {
    secuenciaRef.current++;
    claveConfirmacionRef.current = null;
    setPendienteConfirmacion(false);
    setFalloConfirmacion(null);
    setPrevia(null);
    setConfirmada(null);
    setConfirmando(false);
  };

  const alCambiarCliente = (valor: string) => {
    setClienteId(valor === "" ? "" : Number(valor));
    setArchivo(null);
    setErrorArchivo(undefined);
    setHojas([]);
    setHoja("");
    setPlantillaId("");
    setMapeo({});
    setColumnasElegidas({});
    invalidarPrevia();
  };

  const alElegirArchivo = async (fichero: File | null) => {
    setArchivo(fichero);
    setErrorArchivo(undefined);
    // Otro archivo, otra plantilla: la elegida era para el archivo anterior
    // y su mapeo ya no manda sobre la propuesta nueva.
    setPlantillaId("");
    invalidarPrevia();
    setHojas([]);
    setHoja("");
    if (!fichero || typeof clienteId !== "number") return;
    const miSecuencia = secuenciaRef.current;
    const formulario = new FormData();
    formulario.append("archivo", fichero);
    formulario.append("opciones", JSON.stringify({ cliente_id: clienteId }));
    try {
      const inspeccion = await inspeccionarArchivo(api, formulario);
      if (secuenciaRef.current !== miSecuencia) return;
      setHojas(inspeccion.hojas);
      const primera = inspeccion.hojas[0];
      if (primera) {
        setHoja(primera.nombre);
        // Otro archivo propone desde cero: nada del mapeo anterior se hereda.
        const propuesta = mapeoAutomaticoHoja(primera);
        setMapeo(propuesta.mapeo);
        setColumnasElegidas(propuesta.columnas);
      }
    } catch (error) {
      if (secuenciaRef.current !== miSecuencia) return;
      if (error instanceof ErrorDeApi && error.estado === 403) {
        limpiarPorSinPermiso();
        return;
      }
      setFallo(
        error instanceof ErrorDeApi
          ? error.message
          : "No se pudo inspeccionar el archivo. Revisa tu conexión y vuelve a elegirlo.",
      );
    }
  };

  const formularioDePrevia = (): FormData => {
    const formulario = new FormData();
    if (archivo) formulario.append("archivo", archivo);
    const hojaElegida = hojas.find((h) => h.nombre === hoja);
    const plantillaElegida = plantillas.find((p) => String(p.id) === plantillaId);
    // Si un encabezado se repite en la hoja, la API pide su número de columna
    // por destino (contrato-listo §2).
    const columnas: Record<string, number> = {};
    for (const [destino, encabezado] of Object.entries(mapeo)) {
      const posiciones = hojaElegida?.encabezados
        .map((e, i) => (e === encabezado ? i + 1 : 0))
        .filter((n) => n > 0);
      if (posiciones && posiciones.length > 1 && posiciones[0]) {
        const elegida = columnasElegidas[destino];
        columnas[destino] = elegida && posiciones.includes(elegida) ? elegida : posiciones[0];
      }
    }
    formulario.append(
      "opciones",
      JSON.stringify({
        cliente_id: clienteId,
        hoja: hoja || undefined,
        // Tal como devolvió la inspección; `0` es «sin encabezados, orden fijo».
        fila_encabezado: hojaElegida?.fila_encabezado,
        mapeo,
        ...(Object.keys(columnas).length > 0 ? { columnas } : {}),
        ...(plantillaId
          ? {
              plantilla_id: Number(plantillaId),
              version_plantilla: plantillaElegida?.version ?? null,
            }
          : {}),
        filtro_fecha: modoFiltro === "solo_fecha" && fechaFiltro ? fechaFiltro : null,
      }),
    );
    return formulario;
  };

  const reintentar = async () => {
    if (!pendiente || guardando) return;
    setGuardando(true);
    try {
      await pendiente();
      setPendiente(null);
      setFallo(null);
    } catch (error) {
      if (error instanceof ErrorDeApi) setFallo(error.message);
    } finally {
      setGuardando(false);
    }
  };

  const validar = async () => {
    if (!archivo) {
      setErrorArchivo("Selecciona un archivo de Excel.");
      return;
    }
    // Un segundo envío (Enter en un campo con el primero en curso) no
    // repite la petición ni la clave (R33).
    if (guardando) return;
    const parsed = esquemaOpciones.safeParse({ clienteId, mapeo });
    if (!parsed.success) {
      setFallo(parsed.error.issues[0]?.message ?? "Revisa las opciones.");
      return;
    }
    claveRef.current = nuevaClave();
    const clave = claveRef.current;
    const miSecuencia = secuenciaRef.current;
    setGuardando(true);
    setValidandoPrevia(true);
    setFallo(null);
    const ejecutar = async () => {
      const resultado = await crearVistaPrevia(api, formularioDePrevia(), clave);
      if (secuenciaRef.current !== miSecuencia) return;
      setPrevia(resultado);
      setDiagnosticosAMostrar(10);
      setConfirmada(null);
      anunciar?.(
        `Vista previa lista: ${conConteo(resultado.totales.nuevas, "tramo nuevo", "tramos nuevos")} y ${conConteo(resultado.totales.con_errores, "fila con errores", "filas con errores")}.`,
      );
    };
    try {
      await ejecutar();
    } catch (error) {
      if (secuenciaRef.current !== miSecuencia) return;
      if (error instanceof ErrorDeApi) {
        if (error.estado === 403) {
          limpiarPorSinPermiso();
          return;
        }
        setFallo(error.message);
        if (error.estado === 0 || error.estado >= 500) setPendiente(() => ejecutar);
      } else {
        setFallo("No se pudo validar el archivo. Vuelve a intentarlo.");
        setPendiente(() => ejecutar);
      }
    } finally {
      setValidandoPrevia(false);
      setGuardando(false);
    }
  };

  const guardarPlantillaAhora = async () => {
    if (typeof clienteId !== "number" || !nombrePlantilla.trim()) return;
    const miSecuencia = secuenciaRef.current;
    setGuardando(true);
    setFallo(null);
    try {
      const guardada = await guardarPlantilla(
        api,
        {
          cliente_id: clienteId,
          nombre: nombrePlantilla.trim(),
          encabezados: encabezadosDeHoja,
          mapeo,
        },
        nuevaClave(),
        plantillas.find((p) => String(p.id) === plantillaId)?.version,
      );
      if (secuenciaRef.current !== miSecuencia) return;
      setPlantillas((previas) => [guardada, ...previas.filter((p) => p.id !== guardada.id)]);
      setPlantillaId(String(guardada.id));
      anunciar?.("Plantilla guardada.");
    } catch (error) {
      if (secuenciaRef.current !== miSecuencia) return;
      if (error instanceof ErrorDeApi) setFallo(error.message);
    } finally {
      setGuardando(false);
    }
  };

  const confirmar = async () => {
    if (!previa || guardando) return;
    // Una clave por lote (H3): el doble clic y el reintento tras un resultado
    // incierto repiten la misma, hasta que el lote se confirma o se invalida.
    if (!claveConfirmacionRef.current || claveConfirmacionRef.current.loteId !== previa.lote_id) {
      claveConfirmacionRef.current = { loteId: previa.lote_id, clave: nuevaClave() };
    }
    const clave = claveConfirmacionRef.current.clave;
    const miSecuencia = secuenciaRef.current;
    setGuardando(true);
    setFalloConfirmacion(null);
    try {
      const resultado = await confirmarVistaPrevia(
        api,
        previa.lote_id,
        clave,
        previa.version,
        formularioDePrevia(),
      );
      claveConfirmacionRef.current = null;
      setPendienteConfirmacion(false);
      if (secuenciaRef.current !== miSecuencia) return;
      setConfirmada(resultado);
      setConfirmando(false);
      if (typeof clienteId === "number") {
        void refrescarCatalogo(clienteId);
      }
      anunciar?.(
        `Importación aplicada: ${conConteo(resultado.viajes_creados, "viaje creado", "viajes creados")} y ${conConteo(resultado.tramos_creados, "tramo nuevo", "tramos nuevos")}.`,
      );
    } catch (error) {
      if (secuenciaRef.current !== miSecuencia) return;
      if (error instanceof ErrorDeApi && error.estado === 403) {
        limpiarPorSinPermiso();
        return;
      }
      const conocido = error instanceof ErrorDeApi;
      const incierto =
        !conocido || error.estado === 0 || (error.estado >= 500 && error.codigo !== "solo_lectura");
      setFalloConfirmacion(
        conocido ? error.message : "No se pudo confirmar la importación. Vuelve a intentarlo.",
      );
      if (incierto) setPendienteConfirmacion(true);
    } finally {
      setGuardando(false);
    }
  };

  const descargarDiagnosticos = async () => {
    if (!previa) return;
    try {
      const blob = await descargarErroresCsv(api, previa.lote_id);
      const url = URL.createObjectURL(blob);
      const enlace = document.createElement("a");
      enlace.href = url;
      enlace.download = `diagnosticos-${previa.lote_id}.csv`;
      enlace.click();
      URL.revokeObjectURL(url);
    } catch (error) {
      setFallo(
        error instanceof ErrorDeApi
          ? error.message
          : "No se pudo descargar los diagnósticos. Vuelve a intentarlo.",
      );
    }
  };

  if (rol !== "admin" || sinPermiso) {
    return (
      <Aviso tono="info" titulo="Sin permiso">
        No tienes permiso para esta acción.{" "}
        <EnlaceBoton variante="enlace" to="/inicio">
          Volver a Inicio
        </EnlaceBoton>
      </Aviso>
    );
  }

  const hojaElegida = hojas.find((h) => h.nombre === hoja);
  const ejemploDe = (destino: string): string => {
    // `ejemplo` es siempre string[] en el orden de `encabezados` (contrato);
    // con un encabezado repetido manda la columna elegida para ese destino.
    const ejemplo = hojaElegida?.ejemplo;
    const columna = mapeo[destino] ?? "";
    if (!ejemplo || !columna) return "—";
    const elegida = columnasElegidas[destino];
    const indice =
      elegida && encabezadosDeHoja[elegida - 1] === columna
        ? elegida - 1
        : encabezadosDeHoja.indexOf(columna);
    return indice >= 0 ? (ejemplo[indice] ?? "—") : "—";
  };
  const valorDeSelector = (destino: string): string => {
    const encabezado = mapeo[destino] ?? "";
    if (!encabezado) return "";
    const repetido = encabezadosDeHoja.filter((e) => e === encabezado).length > 1;
    if (!repetido) return encabezado;
    const elegida = columnasElegidas[destino] ?? encabezadosDeHoja.indexOf(encabezado) + 1;
    return `${encabezado}\u0001${elegida}`;
  };
  const selectorColumna = (
    destino: string,
    etiqueta: string,
    obligatorio: boolean,
    ocultarEtiqueta = false,
  ) => (
    <Campo
      tipo="seleccion"
      etiqueta={etiqueta}
      etiquetaOculta={ocultarEtiqueta}
      obligatorio={obligatorio}
      disabled={bloqueado || encabezadosDeHoja.length === 0}
      error={
        obligatorio && encabezadosDeHoja.length > 0 && !mapeo[destino]
          ? "Falta asignar la columna."
          : undefined
      }
      value={valorDeSelector(destino)}
      onChange={(evento) => {
        const valor = evento.currentTarget.value;
        const [encabezado, numero] = valor.split("\u0001");
        setMapeo((actual) => ({ ...actual, [destino]: encabezado ?? "" }));
        setColumnasElegidas((actual) => {
          const siguientes = { ...actual };
          if (numero) siguientes[destino] = Number(numero);
          else delete siguientes[destino];
          return siguientes;
        });
        invalidarPrevia();
      }}
    >
      <option value="">Sin asignar</option>
      {encabezadosDeHoja.map((encabezado, indice) => {
        const repetido = encabezadosDeHoja.filter((e) => e === encabezado).length > 1;
        return (
          <option
            key={`${encabezado}-${indice}`}
            value={repetido ? `${encabezado}\u0001${indice + 1}` : encabezado}
          >
            {repetido ? `${encabezado} (columna ${letraColumna(indice + 1)})` : encabezado}
          </option>
        );
      })}
    </Campo>
  );
  const filasCorrespondencia = (
    destinos: readonly { destino: string; etiqueta: string; obligatorio: boolean }[],
  ) => (
    <>
      <div className="hidden min-w-0 overflow-x-auto sm:block">
        <Table aria-label="Correspondencias de columnas">
          <TableHeader>
            <TableRow>
              <TableHead scope="col">Dato de Tracker</TableHead>
              <TableHead scope="col">Columna del archivo</TableHead>
              <TableHead scope="col">Ejemplo</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {destinos.map(({ destino, etiqueta, obligatorio }) => (
              <TableRow key={destino}>
                <TableHead scope="row" className="text-texto">
                  {etiqueta}
                </TableHead>
                <TableCell>{selectorColumna(destino, etiqueta, obligatorio, true)}</TableCell>
                <TableCell className="wrap-anywhere">{ejemploDe(destino)}</TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </div>
      <ul
        className="flex min-w-0 flex-col gap-4 sm:hidden"
        aria-label="Correspondencias en una columna"
      >
        {destinos.map(({ destino, etiqueta, obligatorio }) => (
          <li key={destino} className="min-w-0">
            {selectorColumna(destino, etiqueta, obligatorio)}
            <p className="text-cuerpo-chico text-texto-2 wrap-anywhere">
              Ejemplo: {ejemploDe(destino)}
            </p>
          </li>
        ))}
      </ul>
    </>
  );

  const soloDuplicados = Boolean(
    previa &&
    previa.totales.nuevas === 0 &&
    previa.totales.omitidas > 0 &&
    previa.totales.con_errores === 0,
  );

  return (
    <form
      noValidate
      className="flex min-w-0 flex-col gap-5"
      onSubmit={(evento) => {
        evento.preventDefault();
        void validar();
      }}
    >
      <Tarjeta
        tono="hoja"
        aria-label="Datos de la importación"
        className="flex min-w-0 flex-col gap-4"
      >
        <h2 className="text-titulo-tarjeta">Cliente, archivo y hoja</h2>
        <div className="grid min-w-0 grid-cols-1 items-start gap-4 lg:grid-cols-3">
          <Campo
            tipo="seleccion"
            etiqueta="Cliente"
            obligatorio
            disabled={bloqueado}
            value={String(clienteId)}
            onChange={(evento) => alCambiarCliente(evento.currentTarget.value)}
          >
            <option value="">Elige un cliente</option>
            {clientes.map((cliente) => (
              <option key={cliente.id} value={cliente.id}>
                {cliente.nombre}
              </option>
            ))}
          </Campo>
          <div className="flex min-w-0 flex-col gap-2">
            <Campo
              ref={entradaArchivoRef}
              tipo="archivo"
              etiqueta="Archivo de Excel"
              ayuda="Solo se admite un archivo XLSX local de valores, hasta 25 MiB y 2 000 filas seleccionadas. Para otras fuentes, exporta los valores a XLSX."
              accept=".xlsx"
              disabled={bloqueado}
              error={errorArchivo}
              onChange={(evento) => void alElegirArchivo(evento.currentTarget.files?.[0] ?? null)}
            />
            {!archivo ? <Vacio>Selecciona un archivo de Excel.</Vacio> : null}
          </div>
          <Campo
            tipo="seleccion"
            etiqueta="Hoja"
            disabled={bloqueado || hojas.length === 0}
            value={hoja}
            onChange={(evento) => {
              const nueva = evento.currentTarget.value;
              setHoja(nueva);
              invalidarPrevia();
              if (!plantillaId) {
                const elegida = hojas.find((h) => h.nombre === nueva);
                if (elegida) {
                  const propuesta = mapeoAutomaticoHoja(elegida);
                  setMapeo(propuesta.mapeo);
                  setColumnasElegidas(propuesta.columnas);
                }
              }
            }}
          >
            <option value="">Sin hoja elegida</option>
            {hojas.map((h) => (
              <option key={h.nombre} value={h.nombre}>
                {h.nombre}
              </option>
            ))}
          </Campo>
        </div>
      </Tarjeta>

      <Tarjeta
        tono="hoja"
        aria-label="Correspondencias y plantilla"
        className="flex min-w-0 flex-col gap-4"
      >
        <h2 className="text-titulo-tarjeta">Correspondencias y plantilla</h2>
        <div className="grid min-w-0 grid-cols-1 items-end gap-4 lg:rejilla-plantilla">
          <Campo
            tipo="seleccion"
            etiqueta="Plantilla"
            disabled={bloqueado}
            value={plantillaId}
            onChange={(evento) => {
              setPlantillaId(evento.currentTarget.value);
              const elegida = plantillas.find((p) => String(p.id) === evento.currentTarget.value);
              if (elegida) {
                setMapeo(elegida.mapeo);
                setColumnasElegidas(primerasColumnas(elegida.mapeo, encabezadosDeHoja));
              }
              invalidarPrevia();
            }}
          >
            <option value="">Mapeo manual</option>
            {plantillas.map((plantilla) => (
              <option key={plantilla.id} value={plantilla.id}>
                {plantilla.nombre}
              </option>
            ))}
          </Campo>
          <Campo
            tipo="texto"
            etiqueta="Nombre de la plantilla"
            disabled={bloqueado}
            value={nombrePlantilla}
            onChange={(evento) => setNombrePlantilla(evento.currentTarget.value)}
          />
          <Boton
            variante="borde"
            disabled={bloqueado || !nombrePlantilla.trim()}
            cargando={guardando}
            onClick={() => void guardarPlantillaAhora()}
          >
            Guardar plantilla
          </Boton>
        </div>
        {typeof clienteId === "number" && plantillas.length === 0 ? (
          <div className="flex flex-col gap-2">
            <Vacio>No hay plantillas para este cliente.</Vacio>
            <div>
              <Boton variante="borde" disabled={bloqueado} onClick={() => setPlantillaId("")}>
                Mapeo manual
              </Boton>
            </div>
          </div>
        ) : null}
        {filasCorrespondencia(DESTINOS.filter((d) => d.obligatorio))}
        <div>
          <Boton
            variante="borde"
            disabled={bloqueado}
            onClick={() => setMostrarOpcionales((actual) => !actual)}
          >
            {mostrarOpcionales ? "Ocultar opcionales" : "Mostrar opcionales"} (
            {DESTINOS.filter((d) => !d.obligatorio).length} opcionales,{" "}
            {DESTINOS.filter((d) => !d.obligatorio && mapeo[d.destino]).length} asignados)
          </Boton>
        </div>
        {mostrarOpcionales ? filasCorrespondencia(DESTINOS.filter((d) => !d.obligatorio)) : null}
      </Tarjeta>

      <Tarjeta tono="hoja" aria-label="Filtro de fecha" className="flex min-w-0 flex-col gap-4">
        <h2 className="text-titulo-tarjeta">Filtro de fecha</h2>
        <div className="grid min-w-0 grid-cols-1 gap-4 sm:grid-cols-2">
          <Campo
            tipo="seleccion"
            etiqueta="Filtro de fecha"
            disabled={bloqueado}
            value={modoFiltro}
            onChange={(evento) => {
              setModoFiltro(evento.currentTarget.value as "solo_fecha" | "toda_la_hoja");
              invalidarPrevia();
            }}
          >
            <option value="solo_fecha">Solo esta fecha</option>
            <option value="toda_la_hoja">Toda la hoja</option>
          </Campo>
          {modoFiltro === "solo_fecha" ? (
            <Campo
              tipo="fecha"
              etiqueta="Fecha"
              disabled={bloqueado}
              value={fechaFiltro}
              onChange={(evento) => {
                setFechaFiltro(evento.currentTarget.value);
                invalidarPrevia();
              }}
            />
          ) : null}
        </div>
      </Tarjeta>

      {soloLectura ? (
        <Aviso tono="info">
          La aplicación está en modo de solo lectura: puedes revisar, pero no validar ni confirmar
          importaciones.
        </Aviso>
      ) : null}
      {fallo ? (
        <Aviso
          tono="error"
          acciones={
            pendiente ? (
              <>
                <Boton variante="borde" cargando={guardando} onClick={() => void reintentar()}>
                  Reintentar
                </Boton>
                <Boton
                  variante="borde"
                  onClick={() => {
                    setPendiente(null);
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
          {pendiente ? " Los campos quedan bloqueados mientras tanto." : null}
        </Aviso>
      ) : null}

      <div className="flex flex-wrap justify-end gap-3">
        <Boton
          type="submit"
          variante="principal"
          disabled={bloqueado || guardando}
          cargando={guardando}
        >
          Validar archivo
        </Boton>
      </div>

      {validandoPrevia || previa ? (
        <section
          aria-label="Vista previa de importación"
          aria-busy={validandoPrevia || undefined}
          className="min-h-48 min-w-0"
        >
          {validandoPrevia && !previa ? (
            <Esqueleto etiqueta="Validando archivo de Excel" className="min-h-48" />
          ) : previa ? (
            <Tarjeta tono="hoja" aria-label="Vista previa" className="flex min-w-0 flex-col gap-4">
              <h2
                ref={tituloPreviaRef}
                tabIndex={-1}
                className="text-titulo-tarjeta outline-none focus-visible:foco"
              >
                Vista previa
              </h2>
              {soloDuplicados ? (
                <div className="flex flex-col gap-3">
                  <Vacio>No hay tramos nuevos por importar.</Vacio>
                  <div>
                    <EnlaceBoton variante="borde" to="/viajes">
                      Ver viajes
                    </EnlaceBoton>
                  </div>
                </div>
              ) : null}
              <fieldset className="grid min-w-0 grid-cols-2 gap-3 sm:grid-cols-5">
                <legend className="sr-only">Totales de la vista previa</legend>
                {(
                  [
                    ["Filas seleccionadas", previa.totales.seleccionadas],
                    ["Tramos nuevos", previa.totales.nuevas],
                    ["Omitidas", previa.totales.omitidas],
                    ["Con errores", previa.totales.con_errores],
                    ["Avisos", previa.totales.avisos ?? 0],
                  ] as const
                ).map(([etiqueta, valor]) => (
                  <div
                    key={etiqueta}
                    className="min-w-0 rounded-tarjeta border border-borde bg-tarjeta p-3"
                  >
                    <p className="text-titulo-tarjeta tabular-nums">{valor}</p>
                    <p className="text-etiqueta text-texto-2 wrap-anywhere">{etiqueta}</p>
                  </div>
                ))}
              </fieldset>
              {previa.totales.con_errores === 0 && previa.totales.nuevas > 0 ? (
                <Aviso tono="exito">Sin errores: la vista previa está lista para confirmar.</Aviso>
              ) : null}
              {diagnosticos.length > 0 ? (
                <>
                  <Campo
                    tipo="seleccion"
                    etiqueta="Mostrar diagnósticos"
                    value={filtroDiagnosticos}
                    onChange={(evento) => {
                      setFiltroDiagnosticos(evento.currentTarget.value);
                      setDiagnosticosAMostrar(10);
                    }}
                  >
                    <option value="todos">Todos</option>
                    <option value="errores">Solo errores</option>
                    <option value="avisos">Solo avisos</option>
                  </Campo>
                  <p className="text-cuerpo-chico text-texto-2 wrap-anywhere">
                    Mostrando {Math.min(diagnosticosAMostrar, diagnosticosVisibles.length)} de{" "}
                    {diagnosticosVisibles.length} diagnósticos.
                  </p>
                  <ul className="flex min-w-0 flex-col gap-2" aria-label="Diagnósticos por fila">
                    {diagnosticosVisibles
                      .slice(0, diagnosticosAMostrar)
                      .map((d: DiagnosticoFila, indice: number) => (
                        <li key={indice} className="text-cuerpo wrap-anywhere">
                          Fila {d.fila}. {d.mensaje} {d.correccion ?? ""}
                        </li>
                      ))}
                  </ul>
                  {diagnosticosAMostrar < diagnosticosVisibles.length ? (
                    <div>
                      <Boton
                        variante="borde"
                        onClick={() => setDiagnosticosAMostrar((actual) => actual + 10)}
                      >
                        Mostrar más diagnósticos
                      </Boton>
                    </div>
                  ) : null}
                  <div>
                    <Boton variante="borde" onClick={() => void descargarDiagnosticos()}>
                      Descargar diagnósticos
                    </Boton>
                  </div>
                </>
              ) : null}
              {previa.totales.con_errores > 0 ? (
                <p className="text-cuerpo-chico text-retraso wrap-anywhere">
                  No se puede confirmar: hay{" "}
                  {conConteo(previa.totales.con_errores, "fila con errores", "filas con errores")}.
                  Corrige el archivo y vuelve a validarlo.
                </p>
              ) : null}
              <div className="flex flex-wrap justify-end gap-3">
                <Boton
                  variante="principal"
                  disabled={
                    bloqueado ||
                    guardando ||
                    previa.totales.con_errores > 0 ||
                    soloDuplicados ||
                    previa.totales.nuevas === 0
                  }
                  onClick={(evento) => {
                    botonConfirmarRef.current = evento.currentTarget;
                    setConfirmando(true);
                  }}
                >
                  Confirmar importación
                </Boton>
              </div>
            </Tarjeta>
          ) : null}
        </section>
      ) : null}

      {confirmada ? (
        <Aviso tono="exito" titulo="Importación aplicada">
          {conConteo(confirmada.viajes_creados, "viaje creado", "viajes creados")} y{" "}
          {conConteo(confirmada.tramos_creados, "tramo nuevo", "tramos nuevos")}.{" "}
          <EnlaceBoton
            variante="enlace"
            to="/viajes"
            search={{
              ...(confirmada.desde ? { desde: confirmada.desde } : {}),
              ...(confirmada.hasta ? { hasta: confirmada.hasta } : {}),
            }}
          >
            Ver viajes
          </EnlaceBoton>
        </Aviso>
      ) : null}
      {falloRefresco !== null ? (
        <Aviso
          tono="error"
          acciones={
            <Boton variante="borde" onClick={() => void refrescarCatalogo(falloRefresco)}>
              Reintentar consulta
            </Boton>
          }
        >
          La importación se guardó, pero no se pudieron actualizar las consultas.
        </Aviso>
      ) : null}

      {pendienteConfirmacion && !confirmando ? (
        <Aviso
          tono="error"
          acciones={
            <Boton variante="borde" cargando={guardando} onClick={() => void confirmar()}>
              Reintentar
            </Boton>
          }
        >
          La confirmación quedó incierta. Tu envío puede haber llegado: reintenta con la misma clave
          antes de volver a validar.
        </Aviso>
      ) : null}

      <Dialogo
        titulo="Confirmar importación"
        abierto={confirmando}
        alCambiar={(abierto) => {
          // A medio envío no se puede cerrar (H3): la respuesta se espera aquí.
          if (!abierto && guardando) return;
          setConfirmando(abierto);
        }}
        focoInicial={cancelarConfirmacionRef}
        devolverFoco={botonConfirmarRef}
      >
        {previa ? (
          <div className="flex min-w-0 flex-col gap-4">
            <p className="text-cuerpo wrap-anywhere">
              Cliente: {clientes.find((c) => c.id === clienteId)?.nombre ?? "—"}. Hoja:{" "}
              {previa.hoja ?? hoja}. Tramos nuevos: {previa.totales.nuevas}. Omitidos:{" "}
              {previa.totales.omitidas}.
            </p>
            {falloConfirmacion ? (
              <Aviso
                tono="error"
                acciones={
                  pendienteConfirmacion ? (
                    <Boton variante="borde" cargando={guardando} onClick={() => void confirmar()}>
                      Reintentar
                    </Boton>
                  ) : null
                }
              >
                {falloConfirmacion}
              </Aviso>
            ) : null}
            <div className="flex flex-wrap justify-end gap-3">
              <Boton
                ref={cancelarConfirmacionRef}
                variante="borde"
                disabled={guardando}
                onClick={() => setConfirmando(false)}
              >
                Cancelar
              </Boton>
              <Boton
                variante="principal"
                cargando={guardando}
                disabled={bloqueado}
                onClick={() => void confirmar()}
              >
                Confirmar importación
              </Boton>
            </div>
          </div>
        ) : null}
      </Dialogo>
    </form>
  );
}
