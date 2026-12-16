// Textos puros de la administración de usuarios (migracion-administracion,
// R3, R7, R9, R15): nombres de rol y de estado de acceso, motivos de revisión
// legibles y validación de nombre y correo. Los tipos salen del contrato
// generado de /api/v2/admin/*.
import type { components } from "../api/tipos";

export type RolEfectivo = components["schemas"]["RolEfectivo"];

/** Roles que la web puede asignar: `admin` queda reservado al operador (R9). */
export type RolAsignable = components["schemas"]["RolAsignable"];

export type OrigenRol = components["schemas"]["OrigenDeRol"] | null;

export type MotivoRolPendiente = components["schemas"]["MotivoDeRevision"] | null;

export type ClienteAsignado = components["schemas"]["ClienteAsignado"];

export type CuentaAdmin = components["schemas"]["CuentaAdmin"];

/** Cliente del catálogo para elegir asignaciones (subconjunto de ClienteAdmin). */
export type ClienteParaAsignar = Pick<
  components["schemas"]["ClienteAdmin"],
  "id" | "nombre" | "activo"
>;

/** Quién actúa, para reconocer su propia cuenta (la sesión no trae id todavía). */
export interface ActorAdmin {
  id?: number;
  correo?: string;
}

const TEXTOS_ROL: Record<RolEfectivo, string> = {
  admin: "Administrador",
  monitorista: "Monitorista",
  cliente_editor: "Cliente editor",
  cliente_lector: "Cliente lector",
};

export function textoRol(rol: RolEfectivo | null | undefined): string {
  return rol ? TEXTOS_ROL[rol] : "Sin rol asignado";
}

export const ROLES_ASIGNABLES: { valor: RolAsignable; etiqueta: string }[] = [
  { valor: "monitorista", etiqueta: "Monitorista" },
  { valor: "cliente_editor", etiqueta: "Cliente editor" },
  { valor: "cliente_lector", etiqueta: "Cliente lector" },
];

export function esRolCliente(rol: RolEfectivo | null | undefined): boolean {
  return rol === "cliente_editor" || rol === "cliente_lector";
}

const MOTIVOS_LEGIBLES: Record<Exclude<MotivoRolPendiente, null>, string> = {
  admin_legacy: "Era administrador en el sistema anterior y su rol lo decide el operador.",
  editor_legacy: "Era editor en el sistema anterior y necesita una decisión de rol.",
  lector_sin_clientes:
    "Era lector sin clientes asignados: necesita clientes y una decisión de rol.",
  rol_legacy_cambio:
    "Su rol anterior cambió y la decisión guardada ya no aplica: necesita una decisión de rol nueva.",
};

export type ClaveEstadoDeAcceso = "activo" | "inactivo" | "pendiente_vinculacion" | "pendiente_rol";

export interface EstadoDeAcceso {
  clave: ClaveEstadoDeAcceso;
  texto: string;
  /** Motivo legible cuando falta el rol; vacío en los demás casos. */
  detalle: string;
}

/**
 * Estado de acceso de una ficha (R3). La inactividad manda; tras ella, un
 * rol ausente se anuncia antes que la falta de vínculo, porque la decisión de
 * rol es lo que el administrador puede resolver en la web.
 */
export function estadoDeAcceso(
  cuenta: Pick<CuentaAdmin, "activo" | "vinculado" | "rol" | "motivo">,
): EstadoDeAcceso {
  if (!cuenta.activo) return { clave: "inactivo", texto: "Inactivo", detalle: "" };
  if (!cuenta.rol) {
    return {
      clave: "pendiente_rol",
      texto: "Pendiente de rol",
      detalle: cuenta.motivo ? MOTIVOS_LEGIBLES[cuenta.motivo] : "Necesita una decisión de rol.",
    };
  }
  if (!cuenta.vinculado) {
    return { clave: "pendiente_vinculacion", texto: "Pendiente de vinculación", detalle: "" };
  }
  return { clave: "activo", texto: "Activo", detalle: "" };
}

/** True si la cuenta es admin o es la del actor: solo se edita el nombre (R9). */
export function esDeOperador(cuenta: CuentaAdmin, actor: ActorAdmin | undefined): boolean {
  if (cuenta.rol === "admin") return true;
  if (!actor) return false;
  if (actor.id !== undefined) return actor.id === cuenta.id;
  if (actor.correo) {
    return actor.correo.trim().toLowerCase() === cuenta.correo.trim().toLowerCase();
  }
  return false;
}

/** Error legible o undefined si el nombre sirve (1 a 150 caracteres, R15). */
export function validarNombre(valor: string): string | undefined {
  const limpio = valor.trim();
  if (!limpio) return "Escribe el nombre de la persona.";
  if (limpio.length > 150) return "El nombre puede tener hasta 150 caracteres.";
  return undefined;
}

/** Error legible o undefined si el correo sirve (hasta 190 caracteres, R15). */
export function validarCorreo(valor: string): string | undefined {
  const limpio = valor.trim();
  if (!limpio) return "Escribe el correo de la persona.";
  if (limpio.length > 190) return "El correo puede tener hasta 190 caracteres.";
  if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(limpio)) return "Escribe un correo válido.";
  return undefined;
}
