// Distancias en español de México (4b/1): el decimal es punto y los miles
// llevan coma («184.2 km», «1,234.5 km»).
const formatoKilometros = new Intl.NumberFormat("es-MX", {
  minimumFractionDigits: 1,
  maximumFractionDigits: 1,
});

export function kilometros(valor: number): string {
  return formatoKilometros.format(valor);
}
