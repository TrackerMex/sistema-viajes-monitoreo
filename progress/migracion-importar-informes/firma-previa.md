# Firma de la vista previa (16) — para la confirmación (R15)

Todo en `api/src/casos/importaciones/analisis.rs`, salvo lo que dice otro
archivo. Las funciones son `pub(super)`: las usa `confirmar.rs`, que vive en
la misma carpeta.

```rust
/// Las opciones del envío, ya leídas. Las arma `routes/importaciones.rs`
/// con `leer_importacion(&archivo.opciones)`, igual en las dos rutas.
pub struct Importacion {
    pub cliente_id: i64,
    pub hoja: String,
    pub fila_encabezado: Option<u32>,
    pub mapeo: BTreeMap<Destino, String>,
    pub columnas: BTreeMap<Destino, u32>,
    pub dia: Option<Fecha>,
    pub plantilla: Option<PlantillaUsada>, // { id: i64, version: String }
}
impl Importacion {
    /// Para la huella del recibo (idempotencia): huella del archivo y opciones.
    pub(super) fn cuerpo(&self, huella_del_archivo: &str) -> serde_json::Value;
}

pub(super) fn huella(bytes: &[u8]) -> String; // SHA-256 en hexadecimal

/// Lo que sale del libro, sin base. FUERA de la transacción: tarda segundos.
pub(super) struct Analisis {
    pub huella_archivo: String,
    pub huella_seleccion: String,
    pub hoja: String,
    pub fila_encabezado: u32,
    pub columnas: BTreeMap<Destino, u32>,
    pub fuera_de_fecha: u32,
    pub filas: Vec<Fila>, // de 1 a 2 000; sin filas ya respondió 400
}
pub(super) async fn analizar(
    importacion: &Importacion, huella_archivo: String, libro: &[u8],
) -> Result<Analisis, AppError>;

/// 404 si el cliente no está activo o la plantilla no existe; 409 si cambió.
pub(super) async fn comprobar(
    tx: &mut TransaccionDeUsuario, importacion: &Importacion,
) -> Result<(), AppError>;

pub(super) struct Revisado {
    pub revision: Revision,       // la misma que recibe `aplicar`
    pub huella_resultado: String,
}
/// Sin bloqueos: la vista previa.
pub(super) async fn revisar(
    tx: &mut TransaccionDeUsuario, cliente_id: i64, filas: &[Fila], ahora: SystemTime,
) -> Result<Revisado, AppError>;
/// Para la confirmación: lee, toma los bloqueos en el orden de la 13
/// (económicos, unidades, operadores, folios, viajes, tramos), relee y revisa.
/// `Err(AppError::Conflicto)`: cambió el conjunto mientras esperaba. Suelta la
/// transacción y repite con otra, hasta `casos::viajes::programacion::INTENTOS`;
/// al agotarlos, `ConflictoDelPortal`.
pub(super) async fn revalidar(
    tx: &mut TransaccionDeUsuario, cliente_id: i64, filas: &[Fila], ahora: SystemTime,
) -> Result<Revisado, AppError>;

/// 403 si la persona ya no es admin en la base (en `casos/importaciones/mod.rs`).
async fn exigir_admin(tx: &mut TransaccionDeUsuario) -> Result<(), AppError>;
```

La vista guardada, en `api/src/db/importaciones.rs`:

```rust
pub struct VistaGuardada {
    pub cliente_id: i64,
    pub version: String,
    pub huella_archivo: String,
    pub huella_seleccion: String,
    pub huella_resultado: String,
    pub nuevas: i64,
    pub con_errores: i64,
    pub confirmada: bool,
}
/// `None`: no existe, es de otra persona (RLS) o es un lote ya importado.
pub async fn vista(tx: &mut TransaccionDeUsuario, lote: i64)
    -> Result<Option<VistaGuardada>, sqlx::Error>;
```

## Cómo se guarda y se compara

`importacion_lotes` guarda tres huellas SHA-256 y la versión:

| Columna | De qué | Se compara con |
|---|---|---|
| `huella_archivo` | los bytes del libro | `huella(&libro)` (antes de analizar) |
| `huella_seleccion` | JSON de cliente, hoja, fila de encabezado y columnas **resueltas**, filtro y plantilla con versión | `analisis.huella_seleccion` |
| `huella_resultado` | estado y hallazgos de cada fila, y los ids y versiones de unidades, operadores y viajes que toca | `revisado.huella_resultado` |
| `version` | las tres juntas | `If-Match` |

Cualquier diferencia es `AppError::ConflictoDelPortal` (409).

## Orden sugerido en `confirmar`

1. Ruta: sesión, admin, `EscrituraNativa`, id, `EnvioArchivoConVersion`
   (está en `routes/archivo.rs`), `leer_importacion`, `plaza.reservar`.
2. Transacción de lectura: `exigir_admin`; `recibo.anterior` (si ya se
   confirmó con esa clave, se devuelve eso y termina, aunque el cliente ya no
   esté activo); `vista` → 404; `confirmada`, versión o archivo distintos →
   409; `con_errores > 0` o `nuevas == 0` → 400; `comprobar`.
3. `analizar`, sin transacción abierta. Selección distinta → 409.
4. `catalogos::abrir` (confirma la fase), `exigir_admin`, `recibo.reservar`,
   `recibo.anterior`, bloqueo asesor `lote:{id}`, otra vez el paso 2,
   `revalidar`, resultado distinto → 409, `aplicar`, `recibo.confirmar`
   (201), `commit`.

El recibo va con `.solo_admin()` y los errores de `anterior` y `confirmar`
con `AppError::para_portal`. La respuesta es `ImportacionConfirmada`, en
`casos/importaciones/resultado.rs`.
