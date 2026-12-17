// migracion-portal-cliente (15, parte D): validación de la captura de los
// catálogos con los límites del diseño §2 de la spec. Los valores importados
// con formatos raros se muestran igual en el formulario; estas funciones solo
// explican qué corregir al guardar (R39).

const EJEMPLO_TELEFONO = "477 123 4567";
const EJEMPLO_CORREO = "ana@example.com";

/** Un teléfono de contacto: 7–20 caracteres entre dígitos, espacios, +, - , ( y ), con al menos 7 dígitos. */
export function errorTelefono(valor: string): string | undefined {
  const limpio = valor.trim();
  if (!limpio) return undefined;
  if (!/^[0-9\s+\-()]+$/.test(limpio)) {
    return `El teléfono solo puede llevar dígitos, espacios, +, -, ( y ). Quita las letras o símbolos, por ejemplo «${EJEMPLO_TELEFONO}».`;
  }
  if (limpio.length < 7 || limpio.length > 20) {
    return `El teléfono debe tener entre 7 y 20 caracteres. Corrige el formato guardado, por ejemplo «${EJEMPLO_TELEFONO}».`;
  }
  const digitos = limpio.replace(/\D/g, "").length;
  if (digitos < 7) {
    return `El teléfono debe tener al menos 7 dígitos. Corrige el formato guardado, por ejemplo «${EJEMPLO_TELEFONO}».`;
  }
  return undefined;
}

/** Un correo de contacto: hasta 254 caracteres, una sola @, sin espacios y con un punto en el dominio. */
export function errorCorreo(valor: string): string | undefined {
  const limpio = valor.trim();
  if (!limpio) return undefined;
  const ejemplo = `por ejemplo «${EJEMPLO_CORREO}»`;
  if (limpio.length > 254) {
    return `El correo es demasiado largo. Debe tener una sola @, sin espacios, y un punto en el dominio, ${ejemplo}.`;
  }
  if (/\s/.test(limpio)) {
    return `El correo no puede llevar espacios: debe tener una sola @, sin espacios, y un punto en el dominio, ${ejemplo}.`;
  }
  if ((limpio.match(/@/g) ?? []).length !== 1) {
    return `El correo debe tener una sola @, sin espacios, ${ejemplo}.`;
  }
  const [local, dominio] = limpio.split("@") as [string, string];
  if (
    !local ||
    !dominio ||
    !dominio.includes(".") ||
    dominio.startsWith(".") ||
    dominio.endsWith(".")
  ) {
    return `El correo debe tener una sola @, sin espacios, y un punto en el dominio, ${ejemplo}.`;
  }
  return undefined;
}

/** El campo que nombra un 400 de la API («Revisa «<campo>»: <regla>.», R5). */
export function campoDelMensaje(mensaje: string): string | undefined {
  return /«([^»]+)»/.exec(mensaje)?.[1];
}

/** Texto listo para enviar: recortado, y vacío como nulo. */
export function textoParaEnviar(valor: string): string | null {
  const limpio = valor.trim();
  return limpio ? limpio : null;
}

/** Verdadero si dos listas de teléfono/correo capturadas son iguales como texto. */
export function mismaLista(una: readonly string[], otra: readonly string[]): boolean {
  return una.length === otra.length && una.every((valor, indice) => valor === otra[indice]);
}
