// migracion-portal-cliente (15, parte D, R67): alta y cambio de un contacto
// del directorio de monitoreo, con varios teléfonos y correos. Los valores
// importados con formatos raros se muestran tal cual; al guardar, la
// validación explica qué corregir en cada medio (R39). Área, prioridad y
// acciones ofrecen las opciones del Planificador (diseño §7) y conservan
// cualquier valor importado que no esté entre ellas. Al editar se manda solo
// lo que cambió.
import { CircleAlert, Plus, X } from "lucide-react";
import { useEffect, useRef, useState, type ChangeEvent } from "react";

import type { ResultadoOperacionPortal } from "../../api/portal";
import { Aviso } from "../Aviso";
import { Boton } from "../Boton";
import { Campo } from "../Campo";
import { Casilla } from "../Casilla";
import { DialogoCatalogo } from "./DialogoCatalogo";
import type { components } from "../../api/tipos";

type ContactoCatalogo = components["schemas"]["Contacto"];
import {
  campoDelMensaje,
  errorCorreo,
  errorTelefono,
  mismaLista,
  textoParaEnviar,
} from "./validacion";

const AREAS = ["Monitoreo", "Seguridad", "Emergencias", "Mantenimiento"] as const;
const PRIORIDADES = [
  { valor: "Critica", etiqueta: "Crítica" },
  { valor: "Relevante", etiqueta: "Relevante" },
  { valor: "Ordinaria", etiqueta: "Ordinaria" },
] as const;
const ACCIONES = ["Realizar Llamada Telefónica", "Enviar Correo", "Generar Informe"] as const;

const MAX_MEDIOS = 10;

function tokensGuardados(valor: string | null | undefined): string[] {
  if (!valor) return [];
  return valor
    .split(",")
    .map((token) => token.trim())
    .filter(Boolean);
}

/** Las opciones conocidas más los valores importados que no están entre ellas. */
function conImportados(conocidos: readonly string[], guardados: readonly string[]): string[] {
  return [...conocidos, ...guardados.filter((valor) => !conocidos.includes(valor))];
}

function camposDe(fila: ContactoCatalogo): Record<string, unknown> {
  const prioridad = fila.prioridad?.trim();
  return {
    nombre: fila.nombre.trim(),
    cargo: textoParaEnviar(fila.cargo ?? ""),
    area: textoParaEnviar(fila.area ?? ""),
    prioridad: prioridad && prioridad !== "Normal" ? prioridad : null,
    telefonos: [...fila.telefonos],
    correos: [...fila.correos],
    acciones: textoParaEnviar(fila.acciones ?? ""),
    observaciones: textoParaEnviar(fila.observaciones ?? ""),
  };
}

function mismoValor(a: unknown, b: unknown): boolean {
  return Array.isArray(a) && Array.isArray(b) ? JSON.stringify(a) === JSON.stringify(b) : a === b;
}

export interface PropsDeDialogoContacto {
  operacion: ResultadoOperacionPortal;
  clienteId: number;
  /** Nulo: alta. La fila abierta: cambio. */
  contacto: ContactoCatalogo | null;
  alCerrar: () => void;
}

export function DialogoContacto({
  operacion,
  clienteId,
  contacto,
  alCerrar,
}: PropsDeDialogoContacto) {
  const bloqueado = operacion.reintentoPendiente;
  const [base, setBase] = useState(contacto);
  const enviadoRef = useRef<Record<string, unknown> | null>(null);
  const bloqueadoPrevio = useRef(bloqueado);
  useEffect(() => {
    const fueBloqueado = bloqueadoPrevio.current;
    bloqueadoPrevio.current = bloqueado;
    if (!fueBloqueado || bloqueado || !base) return;
    if (!contacto) {
      operacion.forzarConflicto();
      return;
    }
    if (contacto.id !== base.id || contacto.version === base.version) return;
    const esperado: Record<string, unknown> = {
      ...camposDe(base),
      ...enviadoRef.current,
    };
    const actual = camposDe(contacto);
    const yaLlego = Object.keys(esperado).every((clave) =>
      mismoValor(actual[clave], esperado[clave]),
    );
    if (yaLlego) setBase(contacto);
    else operacion.forzarConflicto();
  }, [bloqueado, contacto, base, operacion]);
  const [nombre, setNombre] = useState(contacto?.nombre ?? "");
  const [cargo, setCargo] = useState(contacto?.cargo ?? "");
  const [area, setArea] = useState(contacto?.area ?? "");
  const [prioridades, setPrioridades] = useState<string[]>(tokensGuardados(contacto?.prioridad));
  const [telefonos, setTelefonos] = useState<string[]>(
    contacto && contacto.telefonos.length ? [...contacto.telefonos] : [""],
  );
  const [correos, setCorreos] = useState<string[]>(
    contacto && contacto.correos.length ? [...contacto.correos] : [""],
  );
  const [acciones, setAcciones] = useState<string[]>(tokensGuardados(contacto?.acciones));
  const [observaciones, setObservaciones] = useState(contacto?.observaciones ?? "");
  const [pendienteRecarga, setPendienteRecarga] = useState(false);
  useEffect(() => {
    if (!pendienteRecarga) return;
    setPendienteRecarga(false);
    if (!base || !contacto) return;
    if (nombre === base.nombre) setNombre(contacto.nombre);
    if (cargo === (base.cargo ?? "")) setCargo(contacto.cargo ?? "");
    if (area === (base.area ?? "")) setArea(contacto.area ?? "");
    if (mismoValor(prioridades, tokensGuardados(base.prioridad))) {
      setPrioridades(tokensGuardados(contacto.prioridad));
    }
    if (mismoValor(telefonos, base.telefonos.length ? base.telefonos : [""])) {
      setTelefonos(contacto.telefonos.length ? [...contacto.telefonos] : [""]);
    }
    if (mismoValor(correos, base.correos.length ? base.correos : [""])) {
      setCorreos(contacto.correos.length ? [...contacto.correos] : [""]);
    }
    if (mismoValor(acciones, tokensGuardados(base.acciones))) {
      setAcciones(tokensGuardados(contacto.acciones));
    }
    if (observaciones === (base.observaciones ?? "")) {
      setObservaciones(contacto.observaciones ?? "");
    }
    setBase(contacto);
  }, [
    pendienteRecarga,
    contacto,
    base,
    nombre,
    cargo,
    area,
    prioridades,
    telefonos,
    correos,
    acciones,
    observaciones,
  ]);
  const [errorNombre, setErrorNombre] = useState<string | undefined>();
  const [errorGeneral, setErrorGeneral] = useState<string | undefined>();
  const [intento, setIntento] = useState(false);

  const fallo = operacion.fallo;
  const campoApi = fallo?.codigo === "datos_invalidos" ? campoDelMensaje(fallo.mensaje) : undefined;
  const servidorNombre = fallo && campoApi === "nombre" ? fallo.mensaje : undefined;
  const servidorTelefonos = fallo && campoApi === "telefonos" ? fallo.mensaje : undefined;
  const servidorCorreos = fallo && campoApi === "correos" ? fallo.mensaje : undefined;
  // Todo 400 va a su campo, también los de los grupos (prioridad, acciones).
  const servidorCargo = fallo && campoApi === "cargo" ? fallo.mensaje : undefined;
  const servidorArea = fallo && campoApi === "area" ? fallo.mensaje : undefined;
  const servidorPrioridad = fallo && campoApi === "prioridad" ? fallo.mensaje : undefined;
  const servidorAcciones = fallo && campoApi === "acciones" ? fallo.mensaje : undefined;
  const servidorObservaciones = fallo && campoApi === "observaciones" ? fallo.mensaje : undefined;

  const opcionesPrioridad = conImportados(
    PRIORIDADES.map((prioridad) => prioridad.valor),
    prioridades,
  );
  const opcionesAcciones = conImportados(ACCIONES, acciones);
  const areaImportada = area && !(AREAS as readonly string[]).includes(area) ? area : null;

  const guardar = () => {
    setIntento(true);
    const telefonosLimpios = telefonos.map((telefono) => telefono.trim()).filter(Boolean);
    const correosLimpios = correos.map((correo) => correo.trim()).filter(Boolean);
    const nombreError = !nombre.trim()
      ? "El nombre es obligatorio."
      : nombre.trim().length > 150
        ? "El nombre debe tener como máximo 150 caracteres."
        : undefined;
    const generalError =
      !telefonosLimpios.length && !correosLimpios.length
        ? "Agrega al menos un teléfono o un correo para guardar el contacto."
        : undefined;
    const primerTelefonoError = telefonosLimpios
      .map((telefono) => errorTelefono(telefono))
      .find(Boolean);
    const primerCorreoError = correosLimpios.map((correo) => errorCorreo(correo)).find(Boolean);
    setErrorNombre(nombreError);
    setErrorGeneral(generalError);
    if (nombreError || generalError || primerTelefonoError || primerCorreoError) {
      const indiceTelefono = telefonos.findIndex((telefono) => errorTelefono(telefono));
      const indiceCorreo = correos.findIndex((correo) => errorCorreo(correo));
      document
        .getElementById(
          nombreError
            ? "portal-contacto-nombre"
            : indiceTelefono >= 0
              ? `portal-contacto-telefono-${indiceTelefono}`
              : `portal-contacto-correo-${Math.max(indiceCorreo, 0)}`,
        )
        ?.focus();
      return;
    }

    const prioridadTexto = prioridades.join(", ");
    const accionesTexto = acciones.join(", ");
    const cerrar = async (promesa: Promise<boolean>) => {
      if (await promesa) alCerrar();
    };

    if (!base) {
      const cuerpo: components["schemas"]["ContactoNuevo"] = {
        cliente_id: clienteId,
        nombre: nombre.trim(),
        cargo: textoParaEnviar(cargo),
        area: textoParaEnviar(area),
        prioridad: prioridadTexto || null,
        telefonos: telefonosLimpios,
        correos: correosLimpios,
        acciones: accionesTexto || null,
        observaciones: textoParaEnviar(observaciones),
      };
      void cerrar(
        operacion.enviar(
          "POST",
          "/api/v2/contactos",
          cuerpo,
          undefined,
          `Contacto ${nombre.trim()} guardado`,
        ),
      );
      return;
    }

    const cambios: components["schemas"]["CambioDeContacto"] = {};
    if (nombre.trim() !== (base.nombre ?? "").trim()) cambios.nombre = nombre.trim();
    if (textoParaEnviar(cargo) !== (base.cargo ?? null)) cambios.cargo = textoParaEnviar(cargo);
    if (textoParaEnviar(area) !== (base.area ?? null)) cambios.area = textoParaEnviar(area);
    if (prioridadTexto !== (base.prioridad ?? "").trim())
      cambios.prioridad = prioridadTexto || null;
    if (!mismaLista(telefonosLimpios, base.telefonos)) cambios.telefonos = telefonosLimpios;
    if (!mismaLista(correosLimpios, base.correos)) cambios.correos = correosLimpios;
    if (accionesTexto !== (base.acciones ?? "").trim()) cambios.acciones = accionesTexto || null;
    if (textoParaEnviar(observaciones) !== (base.observaciones ?? null))
      cambios.observaciones = textoParaEnviar(observaciones);
    if (!Object.keys(cambios).length) {
      alCerrar();
      return;
    }
    enviadoRef.current = { ...cambios };
    void cerrar(
      operacion.enviar(
        "PATCH",
        `/api/v2/contactos/${base.id}`,
        cambios,
        base.version,
        `Contacto ${nombre.trim()} guardado`,
      ),
    );
  };

  const listaDeMedios = (
    tipo: "telefono" | "correo",
    valores: string[],
    alCambiarValor: (indice: number, valor: string) => void,
    alQuitar: (indice: number) => void,
    alAgregar: () => void,
  ) => (
    <fieldset className="flex min-w-0 flex-col gap-3">
      <legend className="text-cuerpo-chico font-medium text-texto">
        {tipo === "telefono" ? "Teléfonos" : "Correos"}
      </legend>
      <p className="text-cuerpo-chico text-texto-tenue wrap-break-word">
        {tipo === "telefono"
          ? "Cada teléfono: de 7 a 20 caracteres, solo dígitos, espacios, +, -, ( y ), con al menos 7 dígitos."
          : "Cada correo: una sola @, sin espacios y con un punto en el dominio."}
      </p>
      {valores.map((valor, indice) => {
        const errorValor =
          tipo === "telefono"
            ? ((intento ? errorTelefono(valor) : undefined) ??
              (indice === 0 ? servidorTelefonos : undefined))
            : ((intento ? errorCorreo(valor) : undefined) ??
              (indice === 0 ? servidorCorreos : undefined));
        return (
          <div key={indice} className="flex min-w-0 items-start gap-2">
            <div className="min-w-0 flex-1">
              <Campo
                tipo={tipo === "telefono" ? "texto" : "texto"}
                id={`portal-contacto-${tipo}-${indice}`}
                etiqueta={`${tipo === "telefono" ? "Teléfono" : "Correo"} ${indice + 1}`}
                disabled={bloqueado}
                value={valor}
                {...(errorValor ? { error: errorValor } : {})}
                onChange={(evento: ChangeEvent<HTMLInputElement>) =>
                  alCambiarValor(indice, evento.target.value)
                }
              />
            </div>
            <Boton
              variante="texto"
              icono={X}
              etiqueta={`Quitar ${tipo === "telefono" ? "teléfono" : "correo"} ${indice + 1}`}
              disabled={bloqueado || valores.length <= 1}
              onClick={() => alQuitar(indice)}
            />
          </div>
        );
      })}
      <div>
        <Boton
          variante="borde"
          icono={Plus}
          disabled={bloqueado || valores.length >= MAX_MEDIOS}
          onClick={alAgregar}
        >
          Agregar {tipo === "telefono" ? "teléfono" : "correo"}
        </Boton>
      </div>
    </fieldset>
  );

  return (
    <DialogoCatalogo
      titulo={base ? `Editar contacto ${base.nombre}` : "Agregar contacto"}
      operacion={operacion}
      textoBoton="Guardar contacto"
      alCerrar={alCerrar}
      alRecargar={() => setPendienteRecarga(true)}
      falloEnCampo={Boolean(
        servidorNombre ||
        servidorTelefonos ||
        servidorCorreos ||
        servidorCargo ||
        servidorArea ||
        servidorPrioridad ||
        servidorAcciones ||
        servidorObservaciones,
      )}
      alEnviar={() => guardar()}
    >
      {errorGeneral ? <Aviso tono="error">{errorGeneral}</Aviso> : null}
      <Campo
        tipo="texto"
        id="portal-contacto-nombre"
        etiqueta="Nombre"
        obligatorio
        maxLength={150}
        disabled={bloqueado}
        value={nombre}
        error={errorNombre ?? servidorNombre}
        onChange={(evento) => {
          setNombre(evento.target.value);
          if (errorNombre) setErrorNombre(undefined);
        }}
      />
      <Campo
        tipo="texto"
        id="portal-contacto-cargo"
        etiqueta="Cargo"
        maxLength={150}
        disabled={bloqueado}
        value={cargo}
        {...(servidorCargo ? { error: servidorCargo } : {})}
        onChange={(evento) => setCargo(evento.target.value)}
      />
      <Campo
        tipo="seleccion"
        id="portal-contacto-area"
        etiqueta="Área"
        disabled={bloqueado}
        value={area}
        {...(servidorArea ? { error: servidorArea } : {})}
        onChange={(evento) => setArea(evento.target.value)}
      >
        <option value="">Sin área</option>
        {areaImportada ? <option value={areaImportada}>{areaImportada}</option> : null}
        {AREAS.map((opcion) => (
          <option key={opcion} value={opcion}>
            {opcion}
          </option>
        ))}
      </Campo>

      <fieldset className="flex min-w-0 flex-col gap-1">
        <legend className="text-cuerpo-chico font-medium text-texto">Prioridad</legend>
        {servidorPrioridad ? (
          <p className="flex items-center gap-2 text-cuerpo-chico text-retraso">
            <CircleAlert aria-hidden="true" className="size-4 shrink-0" />
            {servidorPrioridad}
          </p>
        ) : null}
        <div className="flex flex-col">
          {opcionesPrioridad.map((valor) => (
            <Casilla
              key={valor}
              etiqueta={
                PRIORIDADES.find((prioridad) => prioridad.valor === valor)?.etiqueta ?? valor
              }
              marcada={prioridades.includes(valor)}
              deshabilitado={bloqueado}
              alCambiar={(marcada) =>
                setPrioridades((previas) =>
                  marcada ? [...previas, valor] : previas.filter((v) => v !== valor),
                )
              }
            />
          ))}
        </div>
      </fieldset>

      {listaDeMedios(
        "telefono",
        telefonos,
        (indice, valor) => {
          setTelefonos((previos) =>
            previos.map((telefono, i) => (i === indice ? valor : telefono)),
          );
          setErrorGeneral(undefined);
        },
        (indice) => setTelefonos((previos) => previos.filter((_, i) => i !== indice)),
        () => setTelefonos((previos) => [...previos, ""]),
      )}
      {listaDeMedios(
        "correo",
        correos,
        (indice, valor) => {
          setCorreos((previos) => previos.map((correo, i) => (i === indice ? valor : correo)));
          setErrorGeneral(undefined);
        },
        (indice) => setCorreos((previos) => previos.filter((_, i) => i !== indice)),
        () => setCorreos((previos) => [...previos, ""]),
      )}

      <fieldset className="flex min-w-0 flex-col gap-1">
        <legend className="text-cuerpo-chico font-medium text-texto">Acciones</legend>
        {servidorAcciones ? (
          <p className="flex items-center gap-2 text-cuerpo-chico text-retraso">
            <CircleAlert aria-hidden="true" className="size-4 shrink-0" />
            {servidorAcciones}
          </p>
        ) : null}
        <div className="flex flex-col">
          {opcionesAcciones.map((valor) => (
            <Casilla
              key={valor}
              etiqueta={valor}
              marcada={acciones.includes(valor)}
              deshabilitado={bloqueado}
              alCambiar={(marcada) =>
                setAcciones((previas) =>
                  marcada ? [...previas, valor] : previas.filter((v) => v !== valor),
                )
              }
            />
          ))}
        </div>
      </fieldset>

      <Campo
        tipo="multilinea"
        id="portal-contacto-observaciones"
        etiqueta="Observaciones"
        maxLength={2000}
        disabled={bloqueado}
        rows={3}
        value={observaciones}
        {...(servidorObservaciones ? { error: servidorObservaciones } : {})}
        onChange={(evento) => setObservaciones(evento.target.value)}
      />
    </DialogoCatalogo>
  );
}
