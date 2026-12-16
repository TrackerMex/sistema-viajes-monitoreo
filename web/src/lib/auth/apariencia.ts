// Apariencia de Clerk (sistema-de-diseno, R29): sus variables salen de
// styles/tokens.css, sin repetir valores aquí. Con colorDanger en `retraso`
// sus errores pasan AA (su rojo por defecto da 3.76:1 sobre blanco). La fuente
// no se pasa: Clerk hereda Inter de la página.
import { valorDeToken } from "../ui/tokens";

export function aparienciaDeClerk() {
  return {
    variables: {
      colorPrimary: valorDeToken("--color-acento"),
      colorPrimaryForeground: valorDeToken("--color-blanco"),
      colorDanger: valorDeToken("--color-retraso"),
      colorSuccess: valorDeToken("--color-ok"),
      colorWarning: valorDeToken("--color-riesgo"),
      colorForeground: valorDeToken("--color-texto"),
      colorMutedForeground: valorDeToken("--color-texto-tenue"),
      colorMuted: valorDeToken("--color-control"),
      colorBackground: valorDeToken("--color-fondo"),
      colorInput: valorDeToken("--color-fondo"),
      colorInputForeground: valorDeToken("--color-texto"),
      colorRing: valorDeToken("--color-acento"),
      colorNeutral: valorDeToken("--color-texto"),
      borderRadius: valorDeToken("--radius-campo"),
    },
  };
}
