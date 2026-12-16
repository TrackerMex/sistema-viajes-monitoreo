// Filtros de tracker (pantalla-despacho, R4 y R7) sobre el toggle-group de
// shadcn: un grupo de píldoras de selección única (aria-pressed), sincronizado
// por el padre con la URL. La opción activa va en negro y las demás con borde
// (DISENO, «Filtros»); cada píldora mide al menos 44 × 44 y el texto se parte.
import { ToggleGroup, ToggleGroupItem } from "./shadcn/toggle-group";

export interface OpcionDeFiltro {
  valor: string;
  texto: string;
}

export interface PropsDeFiltros {
  opciones: readonly OpcionDeFiltro[];
  valor: string;
  alCambiar: (valor: string) => void;
  /** Nombre accesible del grupo («Filtrar viajes»). */
  etiqueta: string;
}

export function Filtros({ opciones, valor, alCambiar, etiqueta }: PropsDeFiltros) {
  return (
    <ToggleGroup
      aria-label={etiqueta}
      value={[valor]}
      onValueChange={(siguiente) => {
        const elegido = siguiente[0];
        if (elegido !== undefined && elegido !== valor) alCambiar(elegido);
      }}
      className="flex flex-wrap items-center gap-2"
    >
      {opciones.map((opcion) => (
        <ToggleGroupItem key={opcion.valor} value={opcion.valor}>
          {opcion.texto}
        </ToggleGroupItem>
      ))}
    </ToggleGroup>
  );
}
