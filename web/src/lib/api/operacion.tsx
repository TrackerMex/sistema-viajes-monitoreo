// R7, R34–R38. La copia serializada permite repetir el envío confirmado
// por el usuario aun si modificó los campos mientras esperaba respuesta.
import { useQueryClient, type QueryClient } from "@tanstack/react-query";
import { useRef, useState } from "react";
import { ErrorDeApi, type ClienteApi, type RutaDeApi } from "../auth/api";
import { useConfirmacion } from "../ui/Toast";
import { Aviso } from "../ui/Aviso";
import { Boton } from "../ui/Boton";
import { useFase } from "./fase";

interface Operacion {
  ruta: RutaDeApi;
  opciones: RequestInit;
  exito: string;
  resolver?: (confirmada: boolean) => void;
}
/**
 * Marca como viejas las consultas operativas (viajes, inicio, despachos,
 * kpis, unidades, etc.) sin tocar `fase` ni `sesion`, y sin pedir las que no
 * están montadas en pantalla.
 */
export async function invalidarConsultasOperativas(
  cliente: QueryClient,
  retirado?: number,
): Promise<void> {
  // Una baja se confirma antes de volver al listado. Invalidar su detalle
  // sin pedir una URL que ya quedó fuera de las lecturas operativas.
  if (retirado !== undefined) {
    await cliente.invalidateQueries({ queryKey: ["viaje", retirado], refetchType: "none" });
  }
  await cliente.invalidateQueries({
    predicate: ({ queryKey: k }) =>
      k[0] !== "fase" &&
      k[0] !== "sesion" &&
      !(retirado !== undefined && k[0] === "viaje" && k[1] === retirado),
  });
}

export function useOperacion(api: ClienteApi) {
  const anunciar = useConfirmacion();
  const fase = useFase(api);
  const cliente = useQueryClient();
  const ocupado = useRef(false);
  const [guardando, marcar] = useState(false);
  const [pendiente, recordar] = useState<Operacion | null>(null);
  const [error, fallo] = useState<string | null>(null);
  const [exito, confirmar] = useState<string | null>(null);
  const [conflicto, revisar] = useState(false);
  const deshabilitado = fase.soloLectura || guardando || !!pendiente || conflicto;
  function refrescar(retirado?: number) {
    return invalidarConsultasOperativas(cliente, retirado);
  }
  async function procesar(op: Operacion) {
    if (ocupado.current || fase.soloLectura) return false;
    ocupado.current = true;
    marcar(true);
    fallo(null);
    confirmar(null);
    try {
      await api(op.ruta, op.opciones);
      recordar(null);
      if (anunciar) anunciar(op.exito);
      else confirmar(op.exito);
      const baja = /^\/api\/v2\/viajes\/(\d+)(?:\/tramos\/\d+)?\/papelera$/.exec(op.ruta);
      await refrescar(baja ? Number(baja[1]) : undefined).catch(() =>
        fallo("Cambio guardado. No se pudo actualizar la consulta."),
      );
      op.resolver?.(true);
      return true;
    } catch (e) {
      const conocido = e instanceof ErrorDeApi;
      const cambio = conocido && e.estado === 409;
      revisar(cambio);
      fallo(
        cambio
          ? "El viaje cambió. Revisa los datos antes de guardar."
          : conocido
            ? e.message
            : "No hubo respuesta de la API.",
      );
      const incierto =
        !conocido || e.estado === 0 || (e.estado >= 500 && e.codigo !== "solo_lectura");
      if (incierto) {
        // Quien hizo `await enviar()` cierra el diálogo o navega al confirmar.
        // Conservar una sola promesa hasta conocer el resultado definitivo,
        // aunque haya varios reintentos. El finally libera el botón mientras tanto.
        if (op.resolver) return false;
        return new Promise<boolean>((resolver) => recordar({ ...op, resolver }));
      }
      recordar(null);
      op.resolver?.(false);
      return false;
    } finally {
      ocupado.current = false;
      marcar(false);
    }
  }
  async function enviar(
    metodo: "PUT" | "POST",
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
          "Idempotency-Key": crypto.randomUUID(),
          "If-Match": JSON.stringify(version),
        },
        body: JSON.stringify(cuerpo),
      },
    });
  }
  const reintentar = pendiente ? () => procesar(pendiente) : null;
  async function actualizar() {
    await refrescar();
    revisar(false);
    fallo(null);
  }
  const aviso = error ? (
    <Aviso
      tono="error"
      acciones={
        conflicto ? (
          <Boton onClick={() => void actualizar()}>Actualizar</Boton>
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
  return { enviar, deshabilitado, guardando, aviso, reintentar };
}
