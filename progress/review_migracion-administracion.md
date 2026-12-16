# review: migracion-administracion

Fecha: 2026-12-16 16:50 CDMX

Veredicto: APROBADO

Versión revisada: `8e12b6d` (HEAD de `feat/migracion-administracion`), diferencia `main...HEAD`. No escribí nada de
este código. La unión con `main`, ya con la 24, se verifica aparte y este veredicto no la cubre.

No hay hallazgos que bloqueen. Hay seis observaciones; conviene corregir la O1 y la O2 antes o poco después de unir.

## Lo que más importaba

| Pregunta | Resultado | Cómo lo comprobé |
|---|---|---|
| ¿Alguien puede subir su propio rol o tocar una cuenta `admin`? | No | Por API: 409 `reservado_al_operador`. Con SQL como `tracker_app`: las funciones lo rechazan. Si se quita esa comprobación, RLS sigue impidiendo conceder `admin` o cambiar el rol de uno |
| ¿Puede quedar la app sin admin? | No | La web no cambia cuentas `admin`. El operador comprueba el último bajo el bloqueo. Quité la comprobación, el bloqueo y el filtro de baneo por separado, y cada cambio hizo fallar sus pruebas |
| ¿Escribe un admin sin 2FA, otro rol o con la capacidad apagada? | No | Las nueve rutas contestan 401, 403 o 503 antes de mirar el cuerpo. La base repite rol y fase dentro de la función |
| ¿Son seguras las funciones `SECURITY DEFINER` de la 0012? | Sí | Las leí completas: `search_path` fijo con `pg_temp` al final, dueño `tracker_administracion` (sin LOGIN, sin BYPASSRLS, sin tablas), `EXECUTE` retirado de `PUBLIC`. No devuelven hashes ni el id de Clerk. Ver O3 sobre funciones de la 0004 |
| ¿La auditoría va en la misma transacción y sin correos? | Sí | Un fallo de auditoría revierte el cambio. Metí el correo en el evento y en el recibo con otra clave, y la prueba de R15/R16 falló las dos veces. Ver O4 |
| ¿Quién lee los eventos administrativos? (`a1cf722`) | `admin` y `monitorista` | Queda la política de la 0007. Ningún rol cliente ni una sesión sin actor los ve. Abrí la política a todos los roles y la prueba nueva falló |
| ¿Siguen el importador y `clerk sincronizar` sin tocar fichas nativas? | Sí | Pruebas de R18 en verde; al quitar el filtro de origen, la prueba falló |
| ¿La web retira los datos al perder el rol? | Sí | Prueba propia en el navegador, a 1440 y 390 px: con los tres catálogos en caché, un 403 al cambiar de pestaña o al guardar quita datos y diálogo. Volver atrás no los muestra |

## Hallazgos (ninguno bloquea)

**O1 · Baja a media · R24, accesibilidad.** `web/src/lib/ui/admin/Usuarios.tsx:596` y `:706`. El error del grupo
«Clientes asignados» es un `<p>` suelto: sin `id`, sin `aria-describedby` en el `fieldset`, sin región viva y sin el
ícono que llevan los demás errores. El foco sigue en «Confirmar», así que un lector de pantalla no anuncia nada.
Para verlo: «Agregar usuario», rol «Cliente editor», «Confirmar» sin marcar clientes. Los campos de texto sí tienen
su error asociado. R24 pide «error asociado»: a la vista se cumple, porque el texto está dentro del grupo; para un
lector de pantalla, no.

**O2 · Baja · prueba que no comprueba lo que dice.** `web/src/lib/ui/admin/Usuarios.test.tsx:573`, «un guardado
rechazado conserva el diálogo y la captura». Hice que el alta de usuario cerrara el diálogo aunque el guardado
fallara y las 47 pruebas de `ui/admin` siguieron en verde: las aserciones corren antes de que el diálogo se cierre.
El código es correcto y la trazabilidad no cita esta prueba. Las que sí cita para R22 funcionan: la de navegador con
503 falla con el mismo cambio en el alta de cliente. El alta de usuario es la que queda sin cubrir.

**O3 · Baja · anterior a esta feature.** `db/migrations/0004_auth_roles.sql:205` y las otras cuatro funciones
`SECURITY DEFINER` de ese archivo fijan `search_path = pg_catalog, public`, sin `pg_temp` al final. Con SQL directo
como `tracker_app`, una tabla temporal llamada `accesos_efectivos` hace que `tracker_rol_actual()` conteste `admin`,
y entonces `tracker_admin_crear_cliente` funciona. No se llega por HTTP: `tracker_app` no tiene LOGIN y no hay SQL
armado con texto. Tampoco da más poder, porque quien ejecuta SQL libre con ese rol ya puede fijar
`tracker.usuario_id` con el id de un admin; lo comprobé. Es defensa en profundidad para una migración posterior.

**O4 · Baja · texto libre del operador.** `--por` y `--nota` llegan al evento tal cual, y ahora también los lee
`monitorista`. La restricción de la base revisa claves, no valores. `docs/despliegue.md` ya pide no escribir ahí
correos, teléfonos ni contraseñas. El evento `usuario_vinculado` incluye el `clerk_user_id`, que no es un secreto.

**O5 · Baja · límite del paquete web.** El paquete principal pesa 485 159 bytes y el límite es 500 000. Quedan
14 841 para lo que sumen la 24 y la 12 al unirse.

**O6 · Entorno, no es de esta feature.** `sqlx::test` nombra cada base temporal con un hash de la ruta de la prueba,
no con `DATABASE_URL`. Dos worktrees que corran `cargo test` a la vez contra el PostgreSQL de `localhost:5433` usan
los mismos nombres y pueden borrarse o bloquearse la base. Esperé a que terminaran las pruebas de la 12 antes de
correr las mías, y usé un PostgreSQL propio para las mutaciones. Si una prueba de Rust falla solo con features en
paralelo, empieza por aquí.

## Mutaciones

Rompí el código en una copia, con un PostgreSQL propio y su carpeta de compilación. Ya borré todo.

**Base, API y operador: 14 de 14 detectadas.** Sin bloqueo administrativo en la web; sin bloqueo en el operador; sin
comprobar el último admin; un baneo cuenta como acceso; cuentas `admin` editables desde la web; función que ignora la
fase; función sin `search_path`; cliente sin versión; correo en el evento; correo en el recibo; `resumen` abierto a
monitorista; bitácora abierta a todos; sincronización que ve fichas nativas; vincular sin correo verificado.

**Web: 13 de 14 detectadas.** Caché tras un 403 al escribir y al consultar, doble envío, reintento con otra clave,
412 sin bloqueo, recarga que desmonta el catálogo, retirar clientes sin confirmar, nombre enviado sin cambios, cuenta
`admin` editable, menú visible para monitorista, guarda de la ruta, y renombrar o dar de alta un cliente cerrando el
diálogo al fallar. Las dos de la guarda y el alta de cliente las probé con Playwright. La que nadie detecta es el
alta de usuario que cierra el diálogo al fallar (O2).

## Checklist C2 — Estado coherente
- [x] Solo una feature `in_progress` en la rama
- [x] `progress/current.md` describe la sesión (sigue diciendo «implementer: en curso»; se actualiza al cerrar)

## Checklist C3 — Arquitectura
- [x] `domain/administracion.rs` no importa SQL, HTTP ni infraestructura
- [x] Un caso de uso por archivo, consultas en `db/`, rutas sin reglas de negocio
- [x] Las pantallas reciben datos por props; el envío vive en `useOperacionAdmin`

## Checklist C4 — TDD
- [x] Cada requisito, de R1 a R24, tiene pruebas que lo nombran. En la web, 45 de 45 citadas llevan el R-id en su
  nombre o en su `describe`
- [ ] Pruebas antes que el código: no en la API. `1e8e723` va después de `7741b7a`, y el informe lo dice. Lo
  compensan las mutaciones de arriba; no lo trato como motivo de rechazo

## Checklist C5 — Trazabilidad
- [x] Sin filas pendientes. Las parejas de archivo y prueba existen y los commits citados están en la rama.
  `validate-feature-gates migracion-administracion done`: código 0
- [x] Los commits siguen el formato con sus R-ids

## Checklist C6 — Spec aprobada
- [x] `status: approved` con la casilla marcada y sus enmiendas fechadas

## Checklist C7 — Sin código huérfano
- [x] N/A: no reemplaza nada en la app nueva

## Checklist C8 — Seguridad
- [x] `audit-deps`: código 0, sin vulnerabilidades en Rust ni en la web
- [x] Sin secretos en el diff (búsqueda por patrones; `gitleaks` no está instalado). Las fotografías del PHP no
  llevan hashes ni claves y el grabador se detiene si aparece uno. Los correos son ficticios
- [x] Entradas nuevas validadas, con prueba de rechazo y anotadas en `docs/security.md`
- [x] Autorización en ruta, función y RLS, con prueba de acceso denegado
- [x] Ningún control desactivado

## Checklist C9 — Stack y dependencias
- [x] Sin dependencias nuevas ni cambios de lockfile. `stack-check` sin avisos
- [x] Migración: paridad con las tres lecturas y las tres escrituras de `src/admin`, con sus diferencias declaradas

## Checklist C10 — Formato del código
- [x] `format --check` sobre los archivos de la feature: al día. El SQL, sin formateador, está ordenado

## Checklist C11 — Producto y diseño propios
- [x] Sin colores ni medidas fuera de los tokens. La única coincidencia de la búsqueda es una expresión regular
- [x] Estados de carga, vacío, error, solo lectura, conflicto y sin permiso. Textos en español de México
- [x] A 390 y 1440 px: sin desborde, controles de 44 px también dentro de los diálogos y foco de vuelta al botón
- [ ] Error asociado en el grupo «Clientes asignados»: ver O1
- Guía de interfaz (`web-design-guidelines`), detalle menor: el campo «Correo» no lleva `spellCheck={false}`, que el
  proyecto ya usa en sus buscadores (`Usuarios.tsx:541`, `Clientes.tsx`)

## Output de ./init.sh

Corrida propia sobre `8e12b6d`, con `DATABASE_URL=…/tracker_dev_14 CARGO_BUILD_JOBS=4`:

```
código de salida: 0
Rust:      575 pruebas pasan, 0 fallan, 6 omitidas (Clerk real, grabar fotografías o web/dist)
Web:       77 archivos, 647 pruebas pasan
Build, lint, formato, typecheck y auditoría: correctos
✅ Todo verde. Listo para trabajar.
```

`misViajes.test.tsx`, la prueba que falló una vez en otra rama, pasó.

Playwright en el puerto 4173, sobre una copia exacta de `8e12b6d` para no cambiar las capturas del repositorio:
código de salida 0, 240 pruebas pasan en los cuatro anchos; 32 son de Administración.

## Lo que no pude comprobar

- **Clerk real.** Es sabido y pasa a la 17. Dependen de él `clerk invitar`, `vincular`, `reconciliar` y `correo`, y
  por tanto que una cuenta nueva llegue a entrar. También el corte de sesión por baneo, aunque Tracker niega el
  acceso por su cuenta en la siguiente petición. El resto de la feature no depende de eso.
- **La unión con `main` y la 24.** Solo vi que no hay conflictos de texto con `main` y que las migraciones no
  repiten número: 0012 aquí, 0013 en la 24 y 0014 en la 12.
- **Un lector de pantalla real.** O1 sale de los atributos de la página, no de escucharla.
- **La vuelta atrás después del corte.** Por lectura del código, reimportar completo borraría las fichas nativas y dejaría sus decisiones de
  rol y vínculos sin ficha, porque no hay llave foránea. La reversa es de la 17, que debe contarlo.
