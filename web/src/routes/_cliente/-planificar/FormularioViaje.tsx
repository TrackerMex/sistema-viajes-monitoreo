// R50–R63: formulario de Planificar viaje (crear, duplicar, agregar tramo y
// corregir), con validación en vivo, resumen, empalmes y envío idempotente.
import { useForm, useStore } from "@tanstack/react-form";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useBlocker } from "@tanstack/react-router";
import { Plus } from "lucide-react";
import { useEffect, useMemo, useRef, useState, type FormEvent, type RefObject } from "react";

import { entreComillas } from "../../../lib/api/portal";
import { ErrorDeApi, type ClienteApi } from "../../../lib/auth/api";
import { aRfc3339, diferenciaDias, esFechaValida } from "../../../lib/dominio/fechas";
import {
  CAMPOS_DE_HORARIO,
  esquemaProgramacion,
  moverTramoDias,
  tramoVacio,
  validarProgramacion,
  type DatosDeProgramacion,
  type HorarioCapturado,
  type OpcionesDeValidacion,
} from "../../../lib/dominio/programacion";
import { Aviso } from "../../../lib/ui/Aviso";
import { Boton } from "../../../lib/ui/Boton";
import { Dialogo } from "../../../lib/ui/Dialogo";
import { Tarjeta } from "../../../lib/ui/Tarjeta";
import { useConfirmacion } from "../../../lib/ui/Toast";
import {
  buscarRutasFrecuentes,
  consultarEmpalmes,
  listarOperadores,
  listarUnidades,
  ocultarRuta,
  type RutaFrecuente,
} from "./apiPlanificar";
import { DatosGenerales } from "./DatosGenerales";
import {
  cuerpoCorregir,
  cuerpoCrear,
  datosDesdeViaje,
  matrizDeCorreccion,
  tramoAPayload,
  type ViajeDetalle,
} from "./envio";
import { BuscadorRutaFrecuente } from "./BuscadorRutaFrecuente";
import { ListaValidaciones, ResumenViaje, type EstadoDisponibilidad } from "./ResumenViaje";
import { TarjetaTramo, type CampoDeTramo } from "./TarjetaTramo";

export type ModoPlanificar = "crear" | "duplicar" | "agregar-tramo" | "corregir";

export interface TerminoDeEnvio {
  viajeId: number;
  folio: string;
  accion: "creado" | "tramo_agregado" | "corregido";
}

interface Props {
  api: ClienteApi;
  clientes: Array<{ id: number; nombre: string }>;
  hoy: string;
  modo: ModoPlanificar;
  escrituraHabilitada: boolean;
  viajePrecargado?: ViajeDetalle | null;
  alTerminar: (termino: TerminoDeEnvio) => void;
  alRecargarViaje?: () => void;
  alResponderSoloLectura?: () => void;
}

interface PropsInternas extends Props {
  referenciaSalida?: {
    sucio: { current: boolean };
    permitir: { current: boolean };
  };
}

const TEXTO_SOLO_LECTURA =
  "No se pueden guardar cambios: la aplicación está en modo de solo lectura.";

function instanteDe(horario: HorarioCapturado): string | null {
  return aRfc3339(horario.fecha, horario.hora);
}

export function FormularioViajeInterno(props: PropsInternas) {
  const { api, clientes, hoy, modo, escrituraHabilitada } = props;
  const viaje = props.viajePrecargado ?? null;
  const anunciar = useConfirmacion();
  const queryClient = useQueryClient();

  const valoresIniciales = useMemo<DatosDeProgramacion>(() => {
    if (viaje && modo !== "crear") {
      const desdeViaje = datosDesdeViaje(viaje, {
        folio: modo === "duplicar" ? "" : viaje.folio,
      });
      if (modo === "agregar-tramo") {
        const ultimaFecha =
          desdeViaje.tramos.at(-1)?.descarga.fecha || desdeViaje.fecha_inicio || hoy;
        return { ...desdeViaje, tramos: [...desdeViaje.tramos, tramoVacio(ultimaFecha)] };
      }
      return desdeViaje;
    }
    return {
      cliente_id: clientes[0]?.id ?? "",
      folio: "",
      fecha_inicio: hoy,
      unidad_id: "",
      operador_id: "",
      tramos: [tramoVacio(hoy)],
    };
    // Solo al montar: la precarga llega antes de montar (la ruta espera).
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const inicialesRef = useRef(valoresIniciales);
  const datosRef = useRef(valoresIniciales);
  const [tocados, setTocados] = useState<ReadonlySet<string>>(new Set());
  const [intento, setIntento] = useState(false);
  const [enviando, setEnviando] = useState(false);
  const [erroresServidor, setErroresServidor] = useState<Record<string, string>>({});
  const [avisoEnvio, setAvisoEnvio] = useState<{
    mensaje: string;
    reintentar: boolean;
    recargar?: boolean;
  } | null>(null);
  const [avisoErrores, setAvisoErrores] = useState<string | null>(null);
  const [empalmeDelEnvio, setEmpalmeDelEnvio] = useState<string | null>(null);
  const claveRef = useRef<{ huella: string; clave: string } | null>(null);
  const permitirPropioRef = useRef(false);
  const permitirSalirRef = props.referenciaSalida?.permitir ?? permitirPropioRef;
  const sucioExternoRef = props.referenciaSalida?.sucio;

  const indiceNuevo = modo === "agregar-tramo" && viaje ? valoresIniciales.tramos.length - 1 : -1;
  // Los tramos precargados se ordenan igual que en `datosDesdeViaje`, para que
  // índices, matrices e instantes guardados coincidan con los del formulario.
  const tramosDelViaje = useMemo(
    () => (viaje ? [...(viaje.tramos ?? [])].sort((a, b) => a.tramo_numero - b.tramo_numero) : []),
    [viaje],
  );
  const matrices = useMemo(
    () => tramosDelViaje.map((tramo) => matrizDeCorreccion(tramo, hoy)),
    [tramosDelViaje, hoy],
  );
  const indicesEditables = useMemo(
    () =>
      modo === "corregir"
        ? matrices.flatMap((matriz, i) => (matriz.editable ? [i] : []))
        : modo === "agregar-tramo"
          ? [indiceNuevo]
          : undefined,
    [modo, matrices, indiceNuevo],
  );
  const folioEditable =
    modo !== "agregar-tramo" &&
    (modo !== "corregir" || matrices.every((matriz) => matriz.editable));

  // La única validación (hallazgos 1/3/5/6): esquema, errores visibles, envío
  // y «Reintentar» comparten estas mismas opciones y su resultado.
  const opcionesValidacion = useMemo<OpcionesDeValidacion>(() => {
    const instantesOriginales = tramosDelViaje.map((tramo) => ({
      salida_patio: tramo.salida_patio ?? null,
      cita_carga: tramo.cita_carga ?? null,
      salida_carga: tramo.salida_carga ?? null,
      descarga: tramo.descarga_programada ?? null,
      regreso_origen: tramo.regreso_origen_programado ?? null,
    }));
    if (modo === "agregar-tramo") {
      const anterior = tramosDelViaje
        .map((tramo, i) => ({ i, estado: tramo.estado }))
        .filter(({ i, estado }) => i < indiceNuevo && estado !== "cancelado")
        .at(-1);
      return {
        indices: [indiceNuevo],
        vecinos: anterior ? [anterior.i] : [],
        camposGenerales: [],
        instantesOriginales,
      };
    }
    if (modo === "corregir") {
      return {
        indices: indicesEditables ?? [],
        vecinos: tramosDelViaje.flatMap((tramo, i) =>
          !matrices[i]?.editable && tramo.estado !== "cancelado" ? [i] : [],
        ),
        camposGenerales: folioEditable ? ["folio"] : [],
        instantesOriginales,
      };
    }
    return {};
  }, [modo, tramosDelViaje, matrices, indicesEditables, folioEditable, indiceNuevo]);

  const esquema = useMemo(
    () => esquemaProgramacion(hoy, opcionesValidacion),
    [hoy, opcionesValidacion],
  );

  const procesarRef = useRef<(datos: DatosDeProgramacion) => Promise<boolean>>(async () => false);

  const form = useForm({
    defaultValues: valoresIniciales,
    validators: { onChange: esquema, onBlur: esquema, onSubmit: esquema },
    onSubmit: async ({ value }) => {
      await procesarRef.current(value);
    },
  });

  const instantanea = useStore(form.store, (estado) => ({
    valores: estado.values,
    errores: estado.errors,
  }));
  const valores = instantanea.valores;
  datosRef.current = valores;

  const clienteId = Number(valores.cliente_id) || 0;
  const catalogosActivos = (modo === "crear" || modo === "duplicar") && clienteId > 0;
  const unidadesConsulta = useQuery({
    queryKey: ["planificar", "unidades", clienteId],
    enabled: catalogosActivos,
    queryFn: async ({ signal }) => (await listarUnidades(api, clienteId, signal)).unidades,
  });
  const operadoresConsulta = useQuery({
    queryKey: ["planificar", "operadores", clienteId],
    enabled: catalogosActivos,
    queryFn: async ({ signal }) => (await listarOperadores(api, clienteId, signal)).operadores,
  });
  const unidades = unidadesConsulta.data ?? [];
  const operadores = operadoresConsulta.data ?? [];

  // Al duplicar, el operador se resuelve desde la unidad precargada (R61).
  const operadorResueltoRef = useRef(false);
  useEffect(() => {
    if (operadorResueltoRef.current || modo !== "duplicar") return;
    if (valores.operador_id !== "" && valores.operador_id !== null) return;
    const unidad = unidades.find((u) => String(u.id) === String(valores.unidad_id));
    const porUnidad = unidad?.operador_id ?? null;
    const porNombre = operadores.find((o) => o.nombre === viaje?.operador)?.id ?? null;
    const resuelto = porUnidad ?? porNombre;
    if (resuelto) {
      operadorResueltoRef.current = true;
      fijar("operador_id", resuelto);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [modo, unidades, operadores, valores.unidad_id, valores.operador_id]);

  // ---- Empalmes en vivo (R56): 400 ms tras el último cambio; la clave de la
  // consulta lleva los parámetros, así que gana la última captura.
  const parametrosEmpalme = useMemo(() => {
    const indices =
      modo === "agregar-tramo"
        ? [indiceNuevo]
        : modo === "corregir"
          ? (indicesEditables ?? [])
          : valores.tramos.map((_, i) => i);
    const unidad =
      modo === "crear" || modo === "duplicar" ? Number(valores.unidad_id) : (viaje?.unidad_id ?? 0);
    const operador =
      modo === "crear" || modo === "duplicar"
        ? Number(valores.operador_id) || undefined
        : undefined;
    if (!unidad || indices.length === 0) return null;
    const inicios: string[] = [];
    const fines: string[] = [];
    for (const indice of indices) {
      const tramo = valores.tramos[indice];
      if (!tramo) return null;
      const salida = instanteDe(tramo.salida_patio);
      const cita = instanteDe(tramo.cita_carga);
      const salidaCarga = instanteDe(tramo.salida_carga);
      const descarga = instanteDe(tramo.descarga);
      if (!salida || !cita || !salidaCarga || !descarga) return null;
      inicios.push(salida);
      fines.push(descarga);
      if (tramo.requiere_regreso_origen) {
        const regreso = instanteDe(tramo.regreso_origen);
        if (regreso) fines.push(regreso);
      }
    }
    inicios.sort();
    fines.sort();
    return {
      unidad,
      operador,
      inicio: inicios[0]!,
      fin: fines.at(-1)!,
      excluirViaje: modo === "duplicar" ? undefined : viaje?.id,
      clave: "",
    };
  }, [valores, modo, viaje, indiceNuevo, indicesEditables]);

  const claveParametros = parametrosEmpalme ? JSON.stringify(parametrosEmpalme) : null;
  const [parametrosConfirmados, setParametrosConfirmados] =
    useState<typeof parametrosEmpalme>(null);
  useEffect(() => {
    if (claveParametros === null) {
      setParametrosConfirmados(null);
      return;
    }
    const temporizador = setTimeout(() => {
      setParametrosConfirmados(parametrosEmpalme);
      setEmpalmeDelEnvio(null);
    }, 400);
    return () => clearTimeout(temporizador);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [claveParametros]);

  const empalmesConsulta = useQuery({
    queryKey: [
      "planificar",
      "empalmes",
      claveParametros && parametrosConfirmados ? JSON.stringify(parametrosConfirmados) : "",
    ],
    enabled: parametrosConfirmados !== null,
    queryFn: async ({ signal }) => {
      const parametros = parametrosConfirmados!;
      return (
        await consultarEmpalmes(
          api,
          {
            unidad: parametros.unidad,
            operador: parametros.operador,
            inicio: parametros.inicio,
            fin: parametros.fin,
            excluirViaje: parametros.excluirViaje,
          },
          signal,
        )
      ).empalmes;
    },
  });

  // REV-G/7 y REV-J/10: mientras la captura no coincida con lo consultado se
  // muestra «Comprobando…» (nunca el resultado anterior), y sin datos se dice
  // qué falta en vez de afirmar disponibilidad.
  const textoFaltaParaEmpalmes = ((): string => {
    const faltan: string[] = [];
    if ((modo === "crear" || modo === "duplicar") && !Number(valores.unidad_id))
      faltan.push("la unidad");
    if ((modo === "crear" || modo === "duplicar") && !Number(valores.operador_id))
      faltan.push("el operador");
    const indicesDeHorarios =
      modo === "agregar-tramo"
        ? [indiceNuevo]
        : modo === "corregir"
          ? (indicesEditables ?? [])
          : valores.tramos.map((_, i) => i);
    const horariosIncompletos = indicesDeHorarios.some((indice) => {
      const tramo = valores.tramos[indice];
      return !tramo || CAMPOS_DE_HORARIO.some((campo) => !instanteDe(tramo[campo]));
    });
    if (horariosIncompletos) faltan.push("los horarios completos");
    const lista =
      faltan.length <= 1
        ? (faltan[0] ?? "")
        : `${faltan.slice(0, -1).join(", ")} y ${faltan.at(-1)}`;
    return `Falta ${lista} para comprobar la disponibilidad.`;
  })();

  const claveConfirmada = parametrosConfirmados ? JSON.stringify(parametrosConfirmados) : null;
  const disponibilidad: EstadoDisponibilidad = empalmeDelEnvio
    ? { estado: "comprobando" }
    : parametrosEmpalme === null
      ? { estado: "sin_datos", falta: textoFaltaParaEmpalmes }
      : claveConfirmada !== claveParametros ||
          empalmesConsulta.isFetching ||
          empalmesConsulta.data === undefined
        ? { estado: "comprobando" }
        : empalmesConsulta.data.length > 0
          ? { estado: "empalme", empalme: empalmesConsulta.data[0]! }
          : { estado: "disponible" };

  // ---- Errores visibles: del servidor, o de la única validación al salir del campo.
  const erroresPuros = useMemo(
    () => validarProgramacion(valores, hoy, opcionesValidacion),
    [valores, hoy, opcionesValidacion],
  );

  function errorVisible(clave: string, campo: string, tramo?: number): string | undefined {
    if (erroresServidor[clave]) return erroresServidor[clave];
    const visible = intento || tocados.has(clave);
    if (!visible) return undefined;
    const puro = erroresPuros.find(
      (error) => error.campo === campo && (tramo === undefined || error.tramo === tramo),
    );
    return puro?.mensaje;
  }

  function marcarTocado(clave: string) {
    setTocados((previos) => {
      if (previos.has(clave)) return previos;
      const siguientes = new Set(previos);
      siguientes.add(clave);
      return siguientes;
    });
  }

  /** El error del servidor de un campo se quita solo cuando su valor cambia. */
  function quitarErrorServidor(clave: string) {
    setErroresServidor((previos) => {
      if (!(clave in previos)) return previos;
      const siguientes = { ...previos };
      delete siguientes[clave];
      return siguientes;
    });
  }

  // ---- Fijadores con propuestas de fecha (R53) y desplazamiento (R61).
  function fijar(campo: string, valor: unknown) {
    (form.setFieldValue as (f: string, v: unknown) => void)(campo, valor);
  }

  const alCambiarFechaInicio = (valor: string) => {
    quitarErrorServidor("fecha_inicio");
    const anteriores = form.state.values;
    const previa = anteriores.fecha_inicio;
    fijar("fecha_inicio", valor);
    if (modo === "duplicar" && esFechaValida(previa) && esFechaValida(valor)) {
      const dias = diferenciaDias(previa, valor);
      if (dias !== 0)
        fijar(
          "tramos",
          anteriores.tramos.map((tramo) => moverTramoDias(tramo, dias)),
        );
      return;
    }
    if ((modo === "crear" || modo === "duplicar") && anteriores.tramos[0]) {
      if (anteriores.tramos[0].salida_patio.fecha === "")
        fijar("tramos[0].salida_patio.fecha", valor);
    }
  };

  const alCambiarHorario = (
    indice: number,
    campo: CampoDeTramo,
    subcampo: "fecha" | "hora",
    valor: string,
  ) => {
    quitarErrorServidor(`${indice}:${campo}`);
    fijar(`tramos[${indice}].${campo}.${subcampo}`, valor);
    if (subcampo !== "fecha" || valor === "") return;
    const actuales = form.state.values;
    const tramo = actuales.tramos[indice];
    if (!tramo) return;
    const orden = ["salida_patio", "cita_carga", "salida_carga", "descarga"] as const;
    const posicion = (orden as readonly string[]).indexOf(campo);
    if (posicion >= 0 && posicion < orden.length - 1) {
      const siguiente = orden[posicion + 1]!;
      if (tramo[siguiente].fecha === "") fijar(`tramos[${indice}].${siguiente}.fecha`, valor);
    }
    if (campo === "descarga" && actuales.tramos[indice + 1]?.salida_patio.fecha === "")
      fijar(`tramos[${indice + 1}].salida_patio.fecha`, valor);
    if (campo === "salida_patio" && indice === 0 && actuales.fecha_inicio === "")
      fijar("fecha_inicio", valor);
  };

  const alCambiarRegreso = (indice: number, marcada: boolean) => {
    fijar(`tramos[${indice}].requiere_regreso_origen`, marcada);
    const tramo = form.state.values.tramos[indice];
    if (!tramo) return;
    if (!marcada) fijar(`tramos[${indice}].regreso_origen`, { fecha: "", hora: "" });
    else if (tramo.regreso_origen.fecha === "")
      fijar(`tramos[${indice}].regreso_origen.fecha`, tramo.descarga.fecha);
  };

  const alCambiarUnidad = (valor: string) => {
    quitarErrorServidor("unidad_id");
    fijar("unidad_id", valor === "" ? "" : Number(valor));
    const unidad = unidades.find((u) => String(u.id) === valor);
    if (unidad) fijar("operador_id", unidad.operador_id ?? "");
  };

  const alAgregarTramo = () => {
    const actuales = form.state.values;
    if (actuales.tramos.length >= 20) return;
    const fecha = actuales.tramos.at(-1)?.descarga.fecha || actuales.fecha_inicio || hoy;
    fijar("tramos", [...actuales.tramos, tramoVacio(fecha)]);
  };

  const alQuitarTramo = (indice: number) => {
    const actuales = form.state.values;
    if (actuales.tramos.length <= 1) return;
    fijar(
      "tramos",
      actuales.tramos.filter((_, i) => i !== indice),
    );
  };

  const alElegirRuta = (indice: number, ruta: RutaFrecuente) => {
    fijar(`tramos[${indice}].ruta`, ruta.ruta ?? "");
    fijar(`tramos[${indice}].origen`, ruta.origen ?? "");
    fijar(`tramos[${indice}].lugar_carga`, ruta.lugar_carga ?? "");
    fijar(`tramos[${indice}].destino`, ruta.destino ?? "");
    fijar(`tramos[${indice}].instrucciones`, ruta.instrucciones ?? "");
  };

  // ---- Envío (R57, R58, R61, R62).
  function clavePara(huella: string): string {
    if (claveRef.current && claveRef.current.huella === huella) return claveRef.current.clave;
    const clave = crypto.randomUUID();
    claveRef.current = { huella, clave };
    return clave;
  }

  /** El foco va al primer campo con error, en el orden del documento. */
  function enfocarPrimerCampoConError() {
    requestAnimationFrame(() => {
      document.querySelector<HTMLElement>('[aria-invalid="true"]')?.focus();
    });
  }

  /** Portón único de envío (REV 1/3): con errores visibles no sale nada. */
  function bloquearPorErrores(total: number) {
    setIntento(true);
    setAvisoEnvio(null);
    setAvisoErrores(`Revisa el formulario: hay ${total} ${total === 1 ? "error" : "errores"}.`);
    enfocarPrimerCampoConError();
  }

  async function procesar(datos: DatosDeProgramacion): Promise<boolean> {
    if (!escrituraHabilitada || enviando) return false;
    const errores = validarProgramacion(datos, hoy, opcionesValidacion);
    if (errores.length > 0) {
      bloquearPorErrores(errores.length);
      return false;
    }
    if ((modo === "agregar-tramo" || modo === "corregir") && !viaje?.version) {
      setAvisoEnvio({
        mensaje: "No se pudo cargar la versión del viaje. Vuelve a cargarlo.",
        reintentar: false,
        recargar: true,
      });
      return false;
    }
    setEnviando(true);
    setAvisoEnvio(null);
    setEmpalmeDelEnvio(null);
    try {
      const version = viaje?.version ?? null;
      let viajeRespuesta: ViajeDetalle | undefined;
      if (modo === "agregar-tramo") {
        const cuerpo = tramoAPayload(datos.tramos[indiceNuevo]!);
        const clave = clavePara(
          JSON.stringify({ ruta: "agregar-tramo", id: viaje!.id, cuerpo, version }),
        );
        const { data } = await api.POST("/api/v2/viajes/{id}/tramos", {
          params: {
            header: { "Idempotency-Key": clave, "If-Match": entreComillas(version!) },
            path: { id: viaje!.id },
          },
          body: cuerpo,
        });
        viajeRespuesta = data?.viaje;
      } else if (modo === "corregir") {
        const cuerpo = cuerpoCorregir(datos, viaje!);
        const clave = clavePara(
          JSON.stringify({ ruta: "corregir", id: viaje!.id, cuerpo, version }),
        );
        const { data } = await api.PATCH("/api/v2/viajes/{id}", {
          params: {
            header: { "Idempotency-Key": clave, "If-Match": entreComillas(version!) },
            path: { id: viaje!.id },
          },
          body: cuerpo,
        });
        viajeRespuesta = data?.viaje;
      } else {
        const cuerpo = cuerpoCrear(datos);
        const clave = clavePara(JSON.stringify({ ruta: "crear", cuerpo }));
        const { data } = await api.POST("/api/v2/viajes", {
          params: { header: { "Idempotency-Key": clave } },
          body: cuerpo,
        });
        viajeRespuesta = data?.viaje;
      }
      const folio = viajeRespuesta?.folio ?? datos.folio.trim();
      const viajeId = viajeRespuesta?.id ?? viaje?.id ?? 0;
      permitirSalirRef.current = true;
      if (modo === "crear" || modo === "duplicar")
        anunciar?.(`Viaje ${folio} enviado a monitoreo · aparece en Mis viajes y en Despacho`);
      else if (modo === "agregar-tramo") anunciar?.(`Tramo agregado al viaje ${folio}`);
      else anunciar?.(`Cambios guardados en el viaje ${folio}`);
      await queryClient.invalidateQueries({
        predicate: (consulta) =>
          consulta.queryKey[0] === "viajes" ||
          consulta.queryKey[0] === "viaje" ||
          consulta.queryKey[0] === "planificar",
      });
      props.alTerminar({
        viajeId,
        folio,
        accion:
          modo === "agregar-tramo"
            ? "tramo_agregado"
            : modo === "corregir"
              ? "corregido"
              : "creado",
      });
      return true;
    } catch (error) {
      tratarErrorDeEnvio(error);
      return false;
    } finally {
      setEnviando(false);
    }
  }
  procesarRef.current = procesar;

  function tratarErrorDeEnvio(error: unknown) {
    if (!(error instanceof ErrorDeApi)) {
      // No vino de la API (el cliente ya envuelve la red en ErrorDeApi):
      // es un error al preparar el envío en la propia web, no la conexión.
      setAvisoEnvio({
        mensaje: "No se pudo preparar el envío. Revisa los datos capturados e inténtalo de nuevo.",
        reintentar: false,
      });
      return;
    }
    const { codigo, estado, message } = error;
    if (codigo === "solo_lectura") {
      props.alResponderSoloLectura?.();
      void queryClient.invalidateQueries({
        predicate: (consulta) => consulta.queryKey[0] === "planificar",
      });
      setAvisoEnvio({ mensaje: message || TEXTO_SOLO_LECTURA, reintentar: false });
      return;
    }
    if (codigo === "empalme") {
      const enOperador = /^el operador/i.test(message);
      setErroresServidor((previos) => ({
        ...previos,
        [enOperador ? "operador_id" : "unidad_id"]: message,
      }));
      setEmpalmeDelEnvio(message);
      enfocarPrimerCampoConError();
      return;
    }
    if (codigo === "folio_repetido") {
      setErroresServidor((previos) => ({ ...previos, folio: message }));
      enfocarPrimerCampoConError();
      return;
    }
    if (estado === 400 && codigo === "datos_invalidos") {
      const campoApi = /«([^»]+)»/.exec(message)?.[1];
      if (campoApi) {
        const clave = claveDesdeCampoApi(campoApi);
        if (clave) {
          setErroresServidor((previos) => ({ ...previos, [clave]: message }));
          enfocarPrimerCampoConError();
          return;
        }
      }
      setAvisoEnvio({ mensaje: message, reintentar: false });
      return;
    }
    if (
      codigo === "conflicto" ||
      codigo === "estado_no_permite" ||
      codigo === "sin_despacho" ||
      codigo === "fuera_de_ventana" ||
      estado === 404
    ) {
      setAvisoEnvio({ mensaje: message, reintentar: false, recargar: true });
      return;
    }
    if (estado === 403) {
      setAvisoEnvio({ mensaje: message, reintentar: false });
      return;
    }
    setAvisoEnvio({
      mensaje: "No se envió el viaje. Revisa tu conexión y vuelve a intentarlo.",
      reintentar: true,
    });
  }

  /**
   * Campo del contrato → clave de error visible en el formulario. La API
   * identifica cada tramo por su número en el viaje en las tres escrituras
   * (crear enumera 1..n al programar; corregir usa `tramo_numero` también
   * para errores de formato, ver `routes/programacion.rs`); si ese número no
   * está en el formulario, no hay campo al que pegarlo y el mensaje va arriba.
   * En agregar-tramo el campo viene sin prefijo y es del tramo nuevo.
   */
  function claveDesdeCampoApi(campoApi: string): string | null {
    const normalizar = (campo: string) =>
      campo === "descarga_programada"
        ? "descarga"
        : campo === "regreso_origen_programado" || campo === "requiere_regreso_origen"
          ? "regreso_origen"
          : campo;
    const deTramo = /^tramos\[(\d+)\]\.(\w+)$/.exec(campoApi);
    if (deTramo) {
      const numero = Number(deTramo[1]);
      const campo = normalizar(deTramo[2]!);
      const numeros =
        modo === "corregir"
          ? tramosDelViaje.map((tramo) => tramo.tramo_numero)
          : valores.tramos.map((_, i) => i + 1);
      const indice = numeros.indexOf(numero);
      return indice >= 0 ? `${indice}:${campo}` : null;
    }
    if (modo === "agregar-tramo") {
      const camposDelTramo = [
        "ruta",
        "origen",
        "lugar_carga",
        "destino",
        "instrucciones",
        "salida_patio",
        "cita_carga",
        "salida_carga",
        "descarga_programada",
        "regreso_origen_programado",
        "requiere_regreso_origen",
      ];
      if (camposDelTramo.includes(campoApi)) return `${indiceNuevo}:${normalizar(campoApi)}`;
    }
    if (["folio", "unidad_id", "operador_id", "cliente_id", "fecha_inicio"].includes(campoApi))
      return campoApi;
    return null;
  }

  const intentarEnviar = async (evento: FormEvent) => {
    evento.preventDefault();
    if (!escrituraHabilitada || enviando) return;
    // El mismo resultado que ve la pantalla: si hay errores, no se envía nada.
    const errores = validarProgramacion(valores, hoy, opcionesValidacion);
    if (errores.length > 0) {
      bloquearPorErrores(errores.length);
      return;
    }
    setAvisoErrores(null);
    await form.handleSubmit();
  };

  // ---- Salir sin enviar (R60): el bloqueo vive en el envoltorio; aquí solo
  // se avisa si hay cambios sin enviar (y se permite salir tras el envío).
  const sucioPropioRef = useRef(false);
  const sucioRef = sucioExternoRef ?? sucioPropioRef;
  useEffect(() => {
    sucioRef.current = JSON.stringify(valores) !== JSON.stringify(inicialesRef.current);
  }, [valores, sucioRef]);

  // Recargar el viaje tras un 409 (R62): si cambia la versión, se reinicia.
  const huellaPrecarga = viaje ? `${viaje.id}:${viaje.version ?? ""}` : null;
  const huellaPreviaRef = useRef(huellaPrecarga);
  useEffect(() => {
    if (!huellaPrecarga || !viaje || huellaPreviaRef.current === huellaPrecarga) return;
    huellaPreviaRef.current = huellaPrecarga;
    const nuevos = datosDesdeViaje(viaje, {
      folio: modo === "duplicar" ? "" : viaje.folio,
    });
    if (modo === "agregar-tramo") {
      const ultimaFecha = nuevos.tramos.at(-1)?.descarga.fecha || nuevos.fecha_inicio || hoy;
      nuevos.tramos = [...nuevos.tramos, tramoVacio(ultimaFecha)];
    }
    inicialesRef.current = nuevos;
    form.reset(nuevos);
    setErroresServidor({});
    setIntento(false);
    setTocados(new Set());
    setAvisoEnvio(null);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [huellaPrecarga]);

  const unidadTexto =
    unidades.find((u) => String(u.id) === String(valores.unidad_id))?.economico ??
    (viaje && String(viaje.unidad_id) === String(valores.unidad_id) ? (viaje.economico ?? "") : "");
  // El detalle no trae `operador_id` (contrato): en agregar/corregir se muestra
  // el nombre que trae el viaje; al duplicar se resuelve desde la unidad.
  const operadorTexto =
    operadores.find((o) => String(o.id) === String(valores.operador_id))?.nombre ??
    (valores.operador_id === "" || valores.operador_id === null ? (viaje?.operador ?? "") : "");

  const erroresGenerales = {
    cliente_id:
      modo === "agregar-tramo" || modo === "corregir"
        ? undefined
        : errorVisible("cliente_id", "cliente_id"),
    folio: errorVisible("folio", "folio"),
    fecha_inicio:
      modo === "agregar-tramo" || modo === "corregir"
        ? undefined
        : errorVisible("fecha_inicio", "fecha_inicio"),
    unidad_id:
      modo === "agregar-tramo" || modo === "corregir"
        ? errorVisible("unidad_id", "unidad_id")
        : errorVisible("unidad_id", "unidad_id"),
    operador_id: errorVisible("operador_id", "operador_id"),
  };
  // En corregir, el folio solo se valida si es editable.
  if (modo === "corregir" && !folioEditable) erroresGenerales.folio = erroresServidor.folio;

  const horariosInvalidos = erroresPuros.filter(
    (error) =>
      (CAMPOS_DE_HORARIO as readonly string[]).includes(error.campo) ||
      error.campo === "regreso_origen",
  );
  const tramoIncompleto = valores.tramos.findIndex((tramo, indice) => {
    if (modo === "agregar-tramo" && indice !== indiceNuevo) return false;
    if (modo === "corregir" && !(indicesEditables ?? []).includes(indice)) return false;
    return CAMPOS_DE_HORARIO.some((campo) => {
      const horario = tramo[campo];
      return !esFechaValida(horario.fecha) || horario.hora.trim() === "";
    });
  });
  const primerTramoFueraDeOrden = horariosInvalidos.find((error) => error.tramo)?.tramo;

  const textoBoton = modo === "corregir" ? "Guardar correcciones" : "Enviar a monitoreo";

  return (
    <div className="grid min-w-0 grid-cols-1 items-start gap-5 lg:grid-cols-3">
      <form
        className="min-w-0 lg:col-span-2"
        noValidate
        onSubmit={(evento) => void intentarEnviar(evento)}
      >
        <div className="flex min-w-0 flex-col gap-4">
          {modo === "duplicar" && viaje ? (
            <Aviso tono="info">
              Copia del viaje {viaje.folio}. Escribe el folio nuevo y revisa la fecha.
            </Aviso>
          ) : null}
          {avisoErrores ? <Aviso tono="error">{avisoErrores}</Aviso> : null}
          {avisoEnvio ? (
            <Aviso
              tono="error"
              acciones={
                avisoEnvio.recargar ? (
                  <Boton
                    variante="borde"
                    onClick={() => {
                      setAvisoEnvio(null);
                      props.alRecargarViaje?.();
                    }}
                  >
                    Volver a cargar
                  </Boton>
                ) : avisoEnvio.reintentar ? (
                  <Boton variante="borde" onClick={() => void procesar(form.state.values)}>
                    Reintentar
                  </Boton>
                ) : undefined
              }
            >
              {avisoEnvio.mensaje}
            </Aviso>
          ) : null}

          <Tarjeta tono="hoja" como="div" className="flex min-w-0 flex-col gap-6">
            <DatosGenerales
              mostrarCliente={
                clientes.length > 1 && modo !== "agregar-tramo" && modo !== "corregir"
              }
              clienteId={valores.cliente_id}
              folio={valores.folio}
              fechaInicio={valores.fecha_inicio}
              hoy={hoy}
              unidadId={valores.unidad_id}
              operadorId={valores.operador_id}
              unidades={unidades}
              operadores={operadores}
              cargandoCatalogos={unidadesConsulta.isPending || operadoresConsulta.isPending}
              deshabilitado={enviando}
              soloLectura={modo === "agregar-tramo" || modo === "corregir"}
              folioEditable={folioEditable}
              errores={erroresGenerales}
              clientes={clientes}
              alCambiarCliente={(valor) => {
                quitarErrorServidor("cliente_id");
                fijar("cliente_id", valor === "" ? "" : Number(valor));
                fijar("unidad_id", "");
                fijar("operador_id", "");
              }}
              alCambiarFolio={(valor) => {
                quitarErrorServidor("folio");
                fijar("folio", valor);
              }}
              alCambiarFechaInicio={alCambiarFechaInicio}
              alCambiarUnidad={alCambiarUnidad}
              alCambiarOperador={(valor) => {
                quitarErrorServidor("operador_id");
                fijar("operador_id", valor === "" ? "" : Number(valor));
              }}
              alSalir={marcarTocado}
            />

            {valores.tramos.map((tramo, indice) => {
              const esNuevo = modo === "agregar-tramo" && indice === indiceNuevo;
              const matriz = modo === "corregir" ? matrices[indice] : undefined;
              const soloLecturaTramo =
                (modo === "agregar-tramo" && !esNuevo) ||
                (modo === "corregir" && !(matriz?.editable ?? true));
              const erroresDeTramo = Object.fromEntries(
                (
                  [
                    "ruta",
                    "origen",
                    "lugar_carga",
                    "destino",
                    "instrucciones",
                    "salida_patio",
                    "cita_carga",
                    "salida_carga",
                    "descarga",
                    "regreso_origen",
                  ] as CampoDeTramo[]
                ).map((campo) => [campo, errorVisible(`${indice}:${campo}`, campo, indice + 1)]),
              ) as Partial<Record<CampoDeTramo, string>>;
              const clienteRuta = Number(valores.cliente_id) || (viaje?.cliente_id ?? 0);
              return (
                <TarjetaTramo
                  key={indice}
                  numero={indice + 1}
                  tramo={tramo}
                  deshabilitado={enviando}
                  soloLectura={soloLecturaTramo}
                  causa={modo === "corregir" ? (matriz?.texto ?? null) : null}
                  mostrarSolicitud={matriz?.causa === "otro_dia"}
                  puedeQuitar={
                    (modo === "crear" || modo === "duplicar") &&
                    valores.tramos.length > 1 &&
                    !soloLecturaTramo
                  }
                  errores={erroresDeTramo}
                  buscador={
                    soloLecturaTramo ? undefined : (
                      <BuscadorRutaFrecuente
                        etiqueta="Ruta frecuente"
                        clienteId={clienteRuta}
                        deshabilitado={enviando}
                        soloLectura={!escrituraHabilitada}
                        alBuscar={async (q, signal) =>
                          (await buscarRutasFrecuentes(api, clienteRuta, q, signal)).rutas
                        }
                        alElegir={(ruta) => alElegirRuta(indice, ruta)}
                        alOcultar={async (ruta) => {
                          await ocultarRuta(
                            api,
                            {
                              cliente_id: clienteRuta,
                              origen: ruta.origen ?? "",
                              lugar_carga: ruta.lugar_carga ?? "",
                              destino: ruta.destino ?? "",
                            },
                            crypto.randomUUID(),
                          );
                        }}
                      />
                    )
                  }
                  alCambiarTexto={(campo, valor) => {
                    quitarErrorServidor(`${indice}:${campo}`);
                    fijar(`tramos[${indice}].${campo}`, valor);
                  }}
                  alCambiarHorario={(campo, subcampo, valor) =>
                    alCambiarHorario(indice, campo, subcampo, valor)
                  }
                  alCambiarRegreso={(marcada) => alCambiarRegreso(indice, marcada)}
                  alSalir={(campo) => marcarTocado(`${indice}:${campo}`)}
                  alQuitar={() => alQuitarTramo(indice)}
                />
              );
            })}

            <div className="flex min-w-0 flex-col gap-3">
              {modo === "crear" || modo === "duplicar" ? (
                <div>
                  <Boton
                    variante="borde"
                    icono={Plus}
                    disabled={enviando || valores.tramos.length >= 20}
                    onClick={alAgregarTramo}
                  >
                    Agregar tramo
                  </Boton>
                </div>
              ) : null}
              <div className="flex min-w-0 flex-wrap items-center gap-3">
                <Boton
                  type="submit"
                  disabled={!escrituraHabilitada || enviando}
                  cargando={enviando}
                >
                  {textoBoton}
                </Boton>
                {!escrituraHabilitada ? (
                  <p className="min-w-0 text-cuerpo-chico text-texto-tenue wrap-break-word">
                    {TEXTO_SOLO_LECTURA}
                  </p>
                ) : null}
              </div>
            </div>
          </Tarjeta>
        </div>
      </form>

      <aside className="flex min-w-0 flex-col gap-5" aria-label="Resumen y validaciones">
        <ResumenViaje datos={valores} unidadTexto={unidadTexto} operadorTexto={operadorTexto} />
        <ListaValidaciones
          horariosEnOrden={primerTramoFueraDeOrden === undefined}
          tramoFueraDeOrden={primerTramoFueraDeOrden}
          tramoIncompleto={tramoIncompleto >= 0 ? tramoIncompleto + 1 : undefined}
          disponibilidad={disponibilidad}
          mensajeEmpalmeDelEnvio={empalmeDelEnvio}
        />
      </aside>
    </div>
  );
}

/** R60: pregunta antes de salir con cambios sin enviar; Esc equivale a seguir. */
export function FormularioViaje(props: Props) {
  const sucioRef = useRef(false);
  const permitirRef = useRef(false);
  const focoSeguirRef = useRef<HTMLElement | null>(null);
  const devolverFocoRef = useRef<HTMLElement | null>(null);
  const blocker = useBlocker({
    withResolver: true,
    shouldBlockFn: () => sucioRef.current && !permitirRef.current,
  });

  return (
    <>
      <FormularioViajeInterno
        {...props}
        referenciaSalida={{ sucio: sucioRef, permitir: permitirRef }}
      />
      <Dialogo
        titulo="¿Salir sin enviar el viaje?"
        abierto={blocker.status === "blocked"}
        alCambiar={(abierto) => {
          if (!abierto) blocker.reset?.();
        }}
        focoInicial={focoSeguirRef}
        devolverFoco={devolverFocoRef}
      >
        <div className="flex min-w-0 flex-col gap-4">
          <p className="text-cuerpo text-texto wrap-break-word">Lo que capturaste se perderá.</p>
          <div className="flex flex-wrap justify-end gap-3">
            <Boton
              ref={focoSeguirRef as RefObject<never>}
              variante="borde"
              onClick={() => blocker.reset?.()}
            >
              Seguir capturando
            </Boton>
            <Boton
              variante="principal"
              onClick={() => {
                permitirRef.current = true;
                blocker.proceed?.();
              }}
            >
              Salir sin enviar
            </Boton>
          </div>
        </div>
      </Dialogo>
    </>
  );
}
