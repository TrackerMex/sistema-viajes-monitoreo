# Encargo: la suite quedó en un ciclo sin fin (X2, tracker-agy)

Tu `pnpm --dir web test` de las 02:36 no está lento: cuatro procesos de Vitest llevan más de 40 minutos al 96 % de CPU. Detén esa corrida (solo la tuya) y trátalo como un defecto de `Dialogo.tsx`, no de las pruebas. Sigue la skill `systematic-debugging`: primero la causa, después el arreglo.

1. **Encuentra el ciclo.** Corre por archivo con un tope de tiempo (`timeout 60 pnpm --dir web exec vitest run <archivo>`), empezando por los que usan temporizadores falsos o abren diálogos. Sospechas mías, sin comprobar: `React.lazy` creado dentro del componente con `useMemo` (React puede descartar ese valor al suspender y volver a empezar), y la precarga de `MarcoApp` con temporizadores falsos. Un `lazy` de módulo, que solo se reemplaza al reintentar, evita lo primero.
2. **Al cerrar se pierde el diálogo de golpe.** `if (!abierto) return null` lo desmonta: se acaba la animación de salida y el regreso del foco queda al azar. Después de la primera apertura tiene que seguir montado y recibir `abierto={false}`, como antes del cambio.
3. **El aviso de fallo** es un diálogo a mano: no atrapa el foco ni lo devuelve con certeza. Que Tab no salga de él, que Esc y «Cerrar» devuelvan el foco al botón, y que sus medidas usen los tokens (`max-w-md`, `z-50` y `p-4` sueltos los revisan las guardianas).
4. Prueba de cada punto, y una que falle si abrir y cerrar 20 veces crea el componente más de una vez.

Luego termina lo que faltaba de `encargo-x2-agy.md`: suite completa, `typecheck`, `lint`, `build` con tamaños, todo Playwright con `E2E_PUERTO=4186` y las mutaciones. Nunca dejes una corrida sin tope de tiempo: 10 minutos la unitaria y 25 la de Playwright. Informe: `informe-x2.md` y `listo-x2.md`.
