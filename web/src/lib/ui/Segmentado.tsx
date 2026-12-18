// Segmentado de tracker (pantalla-detalle-viaje, R9-R17) sobre el tabs de
// shadcn: un grupo de opciones de selección única con semántica de botones
// toggle (aria-pressed), flechas para recorrerlo y objetivos de 44 px. La
// opción elegida va en fondo con borde acento, no solo con color.
import { Tabs, TabsList, TabsTrigger } from "./shadcn/tabs";

export interface OpcionDeSegmentado<T extends string | number = number> {
  valor: T;
  texto: string;
}

export interface PropsDeSegmentado<T extends string | number = number> {
  opciones: readonly OpcionDeSegmentado<T>[];
  valor: T;
  alCambiar: (valor: T) => void;
  etiqueta?: string | undefined;
}

export function Segmentado<T extends string | number = number>({
  opciones,
  valor,
  alCambiar,
  etiqueta = "Tramos",
}: PropsDeSegmentado<T>) {
  return (
    <Tabs
      value={String(valor)}
      onValueChange={(siguiente) => {
        const encontrada = opciones.find((o) => String(o.valor) === siguiente);
        if (encontrada && encontrada.valor !== valor) {
          alCambiar(encontrada.valor);
        }
      }}
    >
      <TabsList
        aria-label={etiqueta}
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
