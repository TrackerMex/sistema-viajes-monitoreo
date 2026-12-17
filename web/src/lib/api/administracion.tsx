// migracion-administracion (R17, R19, R22, R23): envío de las escrituras de
// Administración sobre el patrón de operacion.tsx, sin modificarlo. Crear
// lleva Idempotency-Key; editar y reemplazar llevan If-Match. La respuesta
// solo se confirma con éxito real: ante red caída o 5xx la promesa queda
// pendiente y «Reintentar» repite el mismo envío serializado, con la misma
// clave. Ante 412 la captura se conserva y hay que recargar la ficha; ante
// 409 se muestra el mensaje de la API y se puede corregir y guardar de nuevo.
import { useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef, useState } from "react";

import { ErrorDeApi, type ClienteApi, type RutaDeApi } from "../auth/api";
import { Aviso } from "../ui/Aviso";
import { Boton } from "../ui/Boton";
import { useConfirmacion } from "../ui/Toast";
import { useFase } from "./fase";
import type { components } from "./tipos";

export type ClienteAdmin = components["schemas"]["ClienteAdmin"];
export type ClienteAsignado = components["schemas"]["ClienteAsignado"];
export type RolClienteAdmin = components["schemas"]["RolDeCliente"];
export type RolDeCuenta = components["schemas"]["RolEfectivo"];
export type OrigenRol = components["schemas"]["OrigenDeRol"];
export type MotivoRevision = components["schemas"]["MotivoDeRevision"];
export type CuentaAdmin = components["schemas"]["CuentaAdmin"];
export type ListaClientesAdmin = components["schemas"]["ListaClientesAdmin"];
export type ListaCuentasAdmin = components["schemas"]["ListaCuentasAdmin"];
export type ClienteRecienteAdmin = components["schemas"]["ClienteReciente"];
export type UsuarioRecienteAdmin = components["schemas"]["CuentaReciente"];
export type ResumenAdmin = components["schemas"]["ResumenAdmin"];
export type AltaClienteUsuario = components["schemas"]["AltaClienteUsuario"];

/** Exactamente uno de los dos campos del alta combinada, sobre el esquema. */
export type AltaClienteUsuarioEntrada = ({ cliente_id: number } | { cliente_nombre: string }) &
  Omit<components["schemas"]["ClienteYUsuarioNuevos"], "cliente_id" | "cliente_nombre">;

export interface UsoOperacionAdmin {
  crear: (ruta: RutaDeApi, cuerpo: object, exito: string) => Promise<boolean>;
  editar: (ruta: RutaDeApi, version: string, cuerpo: object, exito: string) => Promise<boolean>;
  reemplazar: (ruta: RutaDeApi, version: string, cuerpo: object, exito: string) => Promise<boolean>;
  guardando: boolean;
  deshabilitado: boolean;
  aviso: React.ReactNode;
}

/** Familia de consultas de Administración: la única que invalida este envío. */
export const CLAVE_ADMIN = ["admin"] as const;

interface OperacionAdmin {
  ruta: RutaDeApi;
  opciones: RequestInit;
  exito: string;
  resolver?: (confirmada: boolean) => void;
}

export function useOperacionAdmin(api: ClienteApi): UsoOperacionAdmin {
  const anunciar = useConfirmacion();
  const fase = useFase(api);
  const cliente = useQueryClient();
  const ocupado = useRef(false);
  const [guardando, marcar] = useState(false);
  const [pendiente, recordar] = useState<OperacionAdmin | null>(null);
  const [error, fallo] = useState<string | null>(null);
  const [exito, confirmar] = useState<string | null>(null);
  const [conflicto, revisar] = useState(false);
  const deshabilitado = fase.soloLectura || guardando || !!pendiente || conflicto;

  async function refrescar() {
    // throwOnError: invalidateQueries no rechaza por sí solo cuando la
    // consulta invalidada falla al recargar; sin esto el aviso de «no se
    // pudo actualizar» nunca salía y «Recargar» desbloqueaba con la
    // versión vieja todavía en la ficha.
    await cliente.invalidateQueries(
      { predicate: ({ queryKey }) => queryKey[0] === "admin" },
      { throwOnError: true },
    );
  }

  async function procesar(operacion: OperacionAdmin) {
    if (ocupado.current || fase.soloLectura) return false;
    ocupado.current = true;
    marcar(true);
    fallo(null);
    confirmar(null);
    try {
      await api(operacion.ruta, operacion.opciones);
      recordar(null);
      revisar(false);
      if (anunciar) anunciar(operacion.exito);
      else confirmar(operacion.exito);
      await refrescar().catch(() => fallo("Cambio guardado. No se pudo actualizar la consulta."));
      operacion.resolver?.(true);
      return true;
    } catch (e) {
      const conocido = e instanceof ErrorDeApi;
      const actualizado = conocido && e.estado === 412;
      revisar(actualizado);
      if (conocido && e.estado === 403 && e.codigo !== "doble_factor_requerido") {
        // La denegación retira la vista y la caché de Administración (R19).
        // Ante doble_factor_requerido actúa el manejo común de la sesión.
        cliente.removeQueries({ queryKey: [...CLAVE_ADMIN] });
      }
      fallo(
        actualizado
          ? "Esta ficha cambió. Vuelve a cargarla antes de guardar."
          : conocido && e.message
            ? e.message
            : "No hubo respuesta de la API.",
      );
      const incierto =
        !conocido || e.estado === 0 || (e.estado >= 500 && e.codigo !== "solo_lectura");
      if (incierto) {
        // La misma lógica que operacion.tsx: una sola promesa hasta el
        // resultado definitivo, aunque haya varios reintentos.
        if (operacion.resolver) return false;
        return new Promise<boolean>((resolver) => recordar({ ...operacion, resolver }));
      }
      recordar(null);
      operacion.resolver?.(false);
      return false;
    } finally {
      ocupado.current = false;
      marcar(false);
    }
  }

  async function crear(ruta: RutaDeApi, cuerpo: object, mensaje: string) {
    if (deshabilitado) return false;
    return procesar({
      ruta,
      exito: mensaje,
      opciones: {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          "Idempotency-Key": crypto.randomUUID(),
        },
        body: JSON.stringify(cuerpo),
      },
    });
  }

  async function conVersion(
    metodo: "PATCH" | "PUT",
    ruta: RutaDeApi,
    version: string,
    cuerpo: object,
    mensaje: string,
  ) {
    if (deshabilitado || !version) return false;
    return procesar({
      ruta,
      exito: mensaje,
      opciones: {
        method: metodo,
        headers: {
          "Content-Type": "application/json",
          "If-Match": JSON.stringify(version),
        },
        body: JSON.stringify(cuerpo),
      },
    });
  }

  const reintentar = pendiente ? () => procesar(pendiente) : null;

  async function recargar() {
    try {
      await refrescar();
    } catch {
      // La ficha sigue con la versión vieja: se conserva el bloqueo del
      // conflicto y el botón «Recargar» para volver a intentarlo.
      fallo("No se pudo recargar la ficha. Vuelve a intentarlo.");
      return;
    }
    revisar(false);
    fallo(null);
  }

  const aviso = error ? (
    <Aviso
      tono="error"
      acciones={
        conflicto ? (
          <Boton onClick={() => void recargar()}>Recargar</Boton>
        ) : reintentar && !fase.soloLectura ? (
          <Boton onClick={() => void reintentar()}>Reintentar</Boton>
        ) : null
      }
    >
      {error}
    </Aviso>
  ) : exito ? (
    <Aviso tono="exito">{exito}</Aviso>
  ) : null;

  return {
    crear,
    editar: (ruta, version, cuerpo, mensaje) => conVersion("PATCH", ruta, version, cuerpo, mensaje),
    reemplazar: (ruta, version, cuerpo, mensaje) =>
      conVersion("PUT", ruta, version, cuerpo, mensaje),
    guardando,
    deshabilitado,
    aviso,
  };
}

/**
 * Vigila las consultas `["admin", …]`: si la API responde 403 (la sesión
 * perdió el rol de admin), retira esas consultas de la caché y avisa al
 * layout para que muestre el aviso sin permiso sin montar datos (R19).
 * Un 403 `doble_factor_requerido` no es falta de rol: lo atiende el manejo
 * común de la sesión (la pantalla de doble factor), no esta guarda.
 */
export function useDenegacionAdmin(): boolean {
  const cliente = useQueryClient();
  const [denegado, marcarDenegado] = useState(false);

  useEffect(() => {
    const suscripcion = cliente.getQueryCache().subscribe((evento) => {
      if (evento.type !== "updated") return;
      const consulta = evento.query;
      if (consulta.queryKey[0] !== "admin") return;
      const error = consulta.state.error;
      if (
        error instanceof ErrorDeApi &&
        error.estado === 403 &&
        error.codigo !== "doble_factor_requerido"
      ) {
        void cliente.removeQueries({ queryKey: [...CLAVE_ADMIN] });
        marcarDenegado(true);
      }
    });
    return () => suscripcion();
  }, [cliente]);

  return denegado;
}
