---
feature: "migracion-administracion"
status: draft
tags: [harness, spec]
---

# Diseño — [[migracion-administracion]]

Ver [[requirements]], [[../../docs/architecture|Arquitectura]] y [[../migracion-auth-roles/design|Diseño de autenticación y roles]]. Este diseño desarrolla las recomendaciones de las preguntas pendientes.

## Contrato de la API

Prefijo `/api/v2/admin`. Toda operación pasa por `UsuarioAdmin` de la feature 4. Los DTO de Axum publican el contrato OpenAPI para regenerar los tipos de la web. Los cuerpos de éxito usan nombres de campo en español, booleanos y fechas RFC 3339. Los errores reutilizan `AppError`. La guarda conserva la precedencia de R1 para los métodos registrados. CORS por lista blanca, HTTPS y demás capas del servidor se aplican al módulo.

| Ruta | Entrada y efecto | Éxito |
| --- | --- | --- |
| `GET /resumen` | Totales y recientes con la fecha de Ciudad de México calculada por un reloj inyectable | 200 con resumen y capacidad de escritura |
| `GET /clientes` | Lista con conteos e identificador de versión por fila | 200 |
| `POST /clientes` | `nombre`, con estado activo al crear | 201 con ficha |
| `PATCH /clientes/{id}` | Uno de `nombre` o `activo`; versión de lectura obligatoria | 200 con ficha |
| `GET /usuarios` | Lista con acceso, clientes e identificador de versión por fila | 200 |
| `POST /usuarios` | `nombre`, `correo`, `rol` y `cliente_ids`; array vacío para monitoreo | 201 con ficha pendiente de vinculación |
| `PATCH /usuarios/{id}` | `nombre` y/o `rol`, o solo `activo`; versión de lectura obligatoria | 200 con ficha |
| `PUT /usuarios/{id}/clientes` | `cliente_ids` como conjunto completo; versión de lectura obligatoria | 200 con ficha y clientes vigentes |
| `POST /cliente-usuario` | Cliente por `cliente_id` o por nombre nuevo, y usuario con nombre, correo y rol cliente | 201 con `cliente_id` y `usuario_id` |

Una lectura de catálogo entrega las capacidades de escritura también al cargar por URL directa. La web adjunta la versión en `If-Match` a cada edición. La versión opaca se deriva del estado editable de la ficha bajo bloqueo, incluidas decisión, estado local, asignaciones y vinculación cuando correspondan. Ausencia de versión da 428 y una versión desactualizada da 412 `ficha_actualizada`. Para reintentar un reemplazo que ya produjo el mismo conjunto, se reconoce primero esa igualdad y se devuelve la ficha actual; las validaciones de actor y permisos siempre se vuelven a aplicar. Las altas (`POST /clientes`, `POST /usuarios`, `POST /cliente-usuario`) aceptan además `Idempotency-Key` UUID y reutilizan los recibos de la 13 (dueña, `progress/orden-api.md`); repetir el mismo UUID devuelve la ficha sin duplicar. Cabeceras por operación: UUID para crear o ejecutar efectos, `If-Match` con versión para cambiar lo leído (428/412 vigentes). Enmienda técnica del 2026-12-16 (revisión cruzada API). Un id válido de ruta sin fila da 404; un id de cliente inexistente en el cuerpo da 400; un cliente inactivo añadido o un conjunto sin cliente activo cuando es obligatorio da 409. Los errores de validación pueden identificar el campo, sin reflejar su valor. El guardado de rol y nombre es atómico.

## PostgreSQL, acceso y concurrencia

- **Roles y asignaciones.** Reutilizar `usuarios`, `clientes`, `usuario_clientes`, `decisiones_rol`, `vinculos_clerk` y `accesos_efectivos`. Una decisión web usa el id autenticado del actor como referencia estable y registra el rol legacy al decidir. Preservar la invalidación de la decisión cuando cambia el rol de origen durante la convivencia. Una decisión manual vigente puede conservar el rol con alcance vacío al desactivar un cliente. Las consultas de cliente y RLS siguen calculando el alcance únicamente con clientes activos. Los roles de monitoreo reciben alcance global por rol. Las asignaciones históricas de una cuenta que pasa a monitoreo se conservan como historial; volver a un rol cliente valida que exista al menos un cliente activo. La edición de rol web exige un usuario activo.
- **Barrera en la base.** Consultas en `db/sesion.rs` con `SET LOCAL ROLE tracker_app` e id local de la sesión. Las funciones administrativas tienen operaciones y resultados explícitos. Para leer el rol, el origen y la existencia de vínculo se expone una proyección administrativa controlada, sin acceso a las tablas de credenciales. Para escrituras, funciones `SECURITY DEFINER` propiedad de un rol sin LOGIN, sin `BYPASSRLS` y ajeno a la propiedad de las tablas, con permisos por operación y políticas RLS limitadas. Usar nombres calificados, `search_path` fijo de esquemas confiables y retirar `EXECUTE` de `PUBLIC`. La función vuelve a comprobar el actor de la transacción por rol efectivo después de tomar el bloqueo. `tracker_app` no recibe DML directo sobre `usuarios`, `clientes`, `usuario_clientes`, `decisiones_rol` ni `vinculos_clerk`; tampoco recibe lectura de `password_hash`. El privilegio del operador de base es distinto del rol HTTP. Los agregados R2 y R4 mantienen la semántica de las tablas del escenario y se prueban con conteos sin multiplicar relaciones.
- **Bloqueos.** Serializar las mutaciones administrativas locales de web y CLI con el mismo bloqueo transaccional antes de leer el estado que se modifica. Bajo ese bloqueo se revalida el actor, se comprueba la versión y se valida el último administrador habilitado contra el estado resultante. Una reducción de administradores exige que quede al menos uno efectivo, activo, vinculado y sin baneo registrado. El bootstrap de la feature 4 se conserva antes de habilitar escrituras. La colación del catálogo conserva la comparación de nombres de MariaDB. Buscar coincidencias bajo el bloqueo evita altas simultáneas sin forzar la deduplicación de clientes importados; el slug usa la restricción única y sufijos `-2`, `-3` en colisión. La edición de un duplicado histórico permite conservar su nombre actual. Normalizar correo al dar de alta y usar la restricción única para detectar conflictos sin reasignar cuentas.
- **Auditoría.** Reutilizar `bitacora_eventos` de la 13 (dueña, `progress/orden-api.md`; esta feature es su dependencia) o extender su esquema si los eventos administrativos requieren nuevas entidades. Una alta combinada emite eventos para las entidades efectivamente creadas o vinculadas. Guardar actor local o identidad declarada del operador, fecha, acción, entidad y valores de negocio pertinentes (rol, estado, ids de vínculos, nombre en cambios de nombre). Excluir correo de auditoría si el id basta para identificar la cuenta. Las escrituras locales de CLI y API guardan su evento con la mutación. Para pasos externos registrar solamente ids, estado observado y resultado confirmado, y permitir reconciliación tras una respuesta perdida.

## Identidad, operación y corte

1. Diferenciar altas nativas de filas importadas con un origen persistido, conservando por defecto el origen legacy. Permitir `password_hash` nulo solo para altas nativas mediante una restricción de esquema. Mantener bcrypt y las conversiones del importador en filas legacy. El valor de compatibilidad de `usuarios.role` en un alta nativa es `editor`, que carece de asignación automática. El rol local de toda ficha nativa lo da su decisión explícita. Si falta esa decisión, queda pendiente.
2. Extender `tracker-api clerk` con operaciones de operador separadas de `importar` y `sincronizar`: invitar una ficha nativa, vincularla con el id de Clerk indicado por el operador y reconciliar el baneo de una ficha vinculada. Reutilizar los límites, timeouts, reintentos y redacción del cliente Backend de la feature 4. El modo de acceso de Clerk sigue restringido. Invitar desde Backend API con entrega y registro alojado por Clerk, enviando solo el correo; ante una repetición, comprobar la invitación pendiente o aceptar el conflicto del proveedor antes de permitir una nueva. Una invitación vencida o revocada se puede volver a emitir sin crear otra ficha. [Invitaciones de Clerk](https://clerk.com/docs/guides/users/inviting) · [Modo de acceso restringido](https://clerk.com/docs/guides/secure/restricting-access).
3. Comprobar la instancia del cliente Backend con el emisor del entorno antes del trámite. Usar como referencia una cuenta de control ya vinculada y validada con una sesión del emisor durante el despliegue. La lectura Backend del id de referencia debe encontrar esa cuenta y, si hay discrepancia o falta la referencia, se detiene el trámite. Para vincular, consultar por id en la misma instancia, exigir correo principal verificado y coincidencia exacta tras recortar y pasar a minúsculas, sin equiparar alias ni ignorar acentos. Bajo bloqueo, comprobar que la ficha conserva el correo y sigue activa, evitar conflictos con ambas restricciones únicas y registrar el vínculo sin huella de contraseña. Los logins siempre resuelven `sub` mediante el vínculo; una mera coincidencia de correo nunca otorga acceso. Repetir el mismo vínculo es idempotente. El operador trata un vínculo conflictivo como una revisión, sin reasociarlo.
4. En una baja, confirmar primero la revocación local. El comando de reconciliación consulta el estado deseado en PostgreSQL, comprueba el vínculo y aplica en Clerk solo el cambio pendiente. Tras error o caída conserva la baja local y permite repetir. Si cambia el estado local mientras Clerk responde, reconciliar con el nuevo estado antes de declarar la operación terminada. El operador limita la modificación de correo a la misma identidad de Clerk con correo nuevo verificado, actualiza la ficha por id y conserva el vínculo. La gestión de roles `admin` sigue por `tracker-api accesos asignar`; las modificaciones de estado de admin pasan por el operador con el mismo control de último admin. `tracker-api accesos lista` sigue siendo una consulta diagnóstica de la vista compartida.
5. La capacidad de escritura vive en la base, se instala apagada y solo el rol de despliegue la habilita. Es la misma que usa `migracion-notificaciones`: la crea la 11 (dueña, `progress/orden-api.md`, decisión del leader, [[../../docs/stack|stack]] §6.2 «Fase de escritura»); esta feature la reutiliza y es su dependencia. Enmienda técnica del 2026-12-16 (revisión cruzada API). Con ella apagada las escrituras responden 503 `solo_lectura`. La API, la UI y las operaciones nativas de operador consultan la misma capacidad. En convivencia, la importación y sincronización heredadas siguen como en feature 4 y las altas web permanecen cerradas. En staging la capacidad se prueba con copia aislada sin sincronización periódica. `migracion-corte` detiene importación y sincronización heredadas antes de habilitar escrituras nativas. Los comandos heredados rechazan la ejecución contra una base habilitada para escrituras nativas. Los hashes importados y los comandos se retiran en `migracion-limpieza`. No agregar credenciales ni variables de entorno a la API o a Vite para aprovisionar.

## Paridad funcional y diferencias

Los tres GET se comparan con sus cuatro fotografías por endpoint de `api/tests/fixtures/paridad/bitacora/src/admin/`: importar el escenario en fecha ancla, vincular el mismo usuario y asignar el rol efectivo de prueba según feature 4. Comparar campos, conteos, listas y orden tras el mapeo explícito. Casos admin con decisión y doble factor reciben 200; sin sesión, 401; lector y editor con decisión de rol no admin, 403. Un editor todavía pendiente obtiene 403 `sin_acceso` antes de la guarda. Para las tres escrituras, añadir casos del PHP aceptado al inventario de fotografías y comparar el estado antes y después, además de la respuesta. Las divergencias se declaran en el mapeo de API v2 y en las pruebas.

| PHP | Cobertura nueva | Diferencia deliberada |
| --- | --- | --- |
| `GET clientes.php` | R2 | Nombres con desempate por id, booleanos y fechas RFC 3339; se mantienen los conteos. |
| `GET usuarios.php` | R3 | Rol efectivo y asignaciones estructuradas; los nombres con coma se conservan; las pestañas legacy quedan fuera de la respuesta. |
| `GET resumen.php` | R4 | Solo GET, hoy en Ciudad de México y rol efectivo en recientes; conserva la inclusión de papelera. |
| `POST clientes.php` | R5, R6, R13 | Alta, renombrado y cambio de estado explícitos; un id ausente da 404 y un alta por nombre existente da 409. |
| `POST usuarios.php` | R7–R9, R11, R12 | Alta y edición por id separadas; email en conflicto no sobrescribe; asignaciones reemplazables con validación completa; Clerk gestiona la identidad. |
| `POST cliente_usuario.php` | R10 | Alta o selección explícita de cliente más usuario nuevo, atómica en PostgreSQL; Clerk se completa después. |

La escritura de usuarios del Planificador queda fuera del portado. Las pruebas de R1 y R18 verifican que el rol efectivo y los permisos se resuelven del lado servidor y que una petición de otro rol carece de efecto sobre terceros. Se mantienen hashes, pestañas y datos de origen para la convivencia del importador.

## Pantallas y pruebas

Dentro del layout de monitoreo, `/admin` muestra Resumen con fila de totales y listas de recientes. `/admin/usuarios` y `/admin/clientes` muestran tablas, o filas apiladas en móvil. El alta combinada está en Clientes. Reusar el marco, barra, formulario, confirmación y `Toast` (de la 13, dueña, `progress/orden-api.md`) de [[../../docs/DISENO|Diseño]], con la composición de navegación y encabezado de `docs/referencia/capturas/01-inicio.webp` (prototipo adoptado el 2026-12-15). Enmienda técnica del 2026-12-16 (revisión cruzada API). Las acciones sensibles muestran una confirmación operable por teclado y devuelven foco al activador. Las mutaciones invalidan el catálogo afectado y los totales al confirmarse. Si llega 403 por cambio de acceso, retirar consultas y caché de Administración antes de mostrar el aviso. Una red caída mantiene la captura local sin mostrar un éxito anticipado.

Probar integración Rust con PostgreSQL, Clerk falso para credenciales, fallas y reintentos, Vitest para estados y guardas y una prueba de navegador para las rutas normales de admin y su uso a 390 px. En staging ensayar invitación, login, MFA, baja y reactivación con la instancia de desarrollo y una cuenta de prueba autorizada. La verificación de la saga de corte pertenece a la feature de corte.

## Archivos afectados al implementar

| Capa | Ruta prevista |
| --- | --- |
| Dominio | `api/src/domain/roles.rs` y validación de políticas administrativas, con el catálogo existente `Rol`. |
| Aplicación | `api/src/casos/administracion/`, `api/src/casos/accesos/` y `api/src/casos/clerk/`, un caso por operación y lógica de operador compartida. |
| Infraestructura | `api/src/routes/administracion.rs`, registro OpenAPI, `api/src/db/administracion.rs`, cliente Backend de Clerk, `api/src/cli/` y migración de esta feature, posterior a autenticación, con permisos, auditoría y modo de escritura. Enmienda técnica del 2026-12-16 (revisión cruzada API). |
| Web | `web/src/routes/_monitoreo/admin/`, menú de monitoreo, cliente API y tipos generados; componentes existentes en `web/src/lib/ui/`. |
| Verificación y operación | `api/tests/`, fotografías de paridad, tests de web, mapeo API v2 y `docs/security.md` para nuevas entradas y guardas. |

## Alternativas descartadas

- Upsert por correo del PHP. Mezcla alta, cambio de identidad y cambios de acceso sobre cuentas existentes.
- Usar metadatos de Clerk para roles o clientes. La aplicación necesita que autorización, asignaciones y RLS cambien con la misma transacción local.
- Aprovisionar desde el servidor HTTP con clave Backend. El trámite de operador permite mantener la clave fuera del proceso web y recuperar efectos externos por separado.
- Otorgar DML administrativo general a `tracker_app`. Aumenta el alcance de las demás rutas y expone operaciones directas sin las validaciones y auditoría del caso de uso.
