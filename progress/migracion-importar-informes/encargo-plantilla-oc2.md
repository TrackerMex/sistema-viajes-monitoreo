# Encargo: plantillas incompletas (16, tracker-oc2)

Tienes razón: guardar una plantilla no debe exigir todos los destinos. Ya lo escribí en `design.md` §4. Aplícalo tú:

1. Prueba en rojo en `importaciones_plantillas.rs`: guardar con cuatro destinos da 201 y devuelve justo esos cuatro; sin ninguno, 400; con un destino reservado, desconocido, vacío, largo o repetido, 400 como hoy. La prueba actual que espera 400 con solo «unidad» cambia de expectativa por la enmienda: cámbiala y nómbrala.
2. Separa en `domain/importaciones/columnas.rs` la revisión de cada correspondencia y la de obligatorios. La vista previa y la confirmación siguen exigiendo los dos; agrega la prueba de que una plantilla incompleta usada sin corregir da 400 con el destino que falta.
3. `importaciones_paridad.rs` completa en verde, sin tocar las fotografías.
4. Web: revisa que `ImportarExcel.tsx` permita guardar y aplicar una plantilla incompleta, y que muestre qué destinos faltan. Si hace falta cambiar algo, hazlo con su prueba.
5. Actualiza el punto 9 de `informe-paridad.md` y `docs/api-v2.md` si lo describe.

Corre solo tus archivos de prueba en 5433. `analisis.rs`, `vista_previa.rs` y `confirmar.rs` son de otro agente. Sin commit. Informe: `informe-plantilla.md` y `listo-plantilla.md`.
