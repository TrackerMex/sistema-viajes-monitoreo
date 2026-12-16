# Administración de clientes y cuentas

16 de diciembre de 2026 · `feat/migracion-administracion`

## Qué hace

- **Web.** Administración tiene tres pestañas: Resumen, Clientes y Usuarios. Solo entra `admin` con segundo factor. Se dan altas, se editan fichas, se asignan clientes y se da de baja o se reactiva.
- **API.** Nueve operaciones en `/api/v2/admin`. Un alta lleva la clave del envío y repetirla no duplica. Un cambio lleva la versión de la ficha, así que nadie pisa lo que guardó otra persona.
- **Base.** La migración `0012` cierra las escrituras en funciones de un rol propio. Cada cambio guarda su evento en la misma transacción.
- **Operador.** `clerk invitar`, `vincular`, `reconciliar` y `correo`; `accesos desactivar` y `reactivar`. Las cuentas `admin` y la propia se cambian solo por aquí, y nunca se puede quitar al último admin.

## Decisiones del leader

- R8 admite también las cuentas importadas que lleguen sin vínculo al corte.
- R11 admite asignar clientes a `monitorista` y a cuentas sin rol decidido.

Las demás están en `informe-api.md` e `informe-operador.md`.

## Lo que el revisor debe saber

- **Orden de las pruebas.** Las de lectura y escritura de la API se escribieron junto con el código, no antes. Como evidencia de que detectan fallas hay 11 mutaciones del SQL: nueve se detectaron desde el inicio, una destapó una comprobación que faltaba y ya está, y otra no cambia nada porque RLS exige lo mismo.
- **Archivos de otras features.** Cambiaron `api/tests/lectura_recursos.rs` (13) y `db/produccion/arranque.sql`. El motivo está en `informe-api.md`.
- **Clerk real no se probó.** Todo corre contra un servidor falso. El ensayo necesita las claves del humano y pasa a la 17.
- **La `0012` cambió durante el trabajo.** Una base que aplicó la primera versión hay que recrearla.

## Verificación integral

`./init.sh` completo sobre `e106ce6`, con la base `tracker_dev_14`: código de salida 0. 575 pruebas de Rust y 647 de la web, todas pasan.

La primera corrida falló en tres pruebas de la web. Dos eran de esta feature: el paquete principal pesaba 534 724 bytes, sobre un límite de 500 000, y la lista esperada del menú no incluía «Administración». La tercera era una espera de un segundo con la máquina ocupada. Está en `informe-web-final.md`.

Después, el ensayo de unión con la 24 mostró que la `0012` ocultaba los eventos administrativos a `monitorista`, contra la decisión N5 de `pantalla-bitacora`. Se corrigió en `a1cf722`.
