// Segmentado de tracker (pantalla-detalle-viaje, R9-R17) sobre el tabs de
// shadcn: un grupo de opciones de selección única con semántica de botones
// toggle (aria-pressed), flechas para recorrerlo y objetivos de 44 px. La
// opción elegida va en fondo con borde acento, no solo con color.
import { Tabs, TabsList, TabsTrigger } from "./shadcn/tabs";

export interface OpcionDeSegmentado {
  valor: number;
  texto: string;
}

export interface PropsDeSegmentado {
  opciones: OpcionDeSegmentado[];
  valor: number;
  alCambiar: (numero: number) => void;
}

export function Segmentado({ opciones, valor, alCambiar }: PropsDeSegmentado) {
  return (
    <Tabs
      value={String(valor)}
      onValueChange={(siguiente) => {
        const elegido = Number(siguiente);
        if (Number.isInteger(elegido) && elegido !== valor) alCambiar(elegido);
      }}
    >
      <TabsList
        aria-label="Tramos"
        render={(props) => <fieldset {...props} role={undefined} />}
        className="flex h-auto min-h-11 flex-wrap items-center gap-1 rounded-pildora bg-control p-1"
      >
        {opciones.map((opcion) => (
          <TabsTrigger
            key={opcion.valor}
            render={(props) => (
              <button {...props} type="button" role={undefined} aria-selected={undefined} />
            )}
            value={String(opcion.valor)}
            aria-pressed={opcion.valor === valor}
            className="rounded-pildora border border-transparent aria-pressed:border-acento aria-pressed:bg-fondo"
          >
            {opcion.texto}
          </TabsTrigger>
        ))}
      </TabsList>
    </Tabs>
  );
}
