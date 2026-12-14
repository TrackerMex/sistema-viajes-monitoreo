-- ============================================================================
-- Lo que el PHP del Planificador usa y legacy/bitacora/docker/db/01_schema.sql
-- no crea: la tabla operadores y las 11 columnas de db/migrations/README.md
-- («Diferencias con 01_schema.sql que salen del PHP»). Las pruebas del
-- importador la cargan después de 01_schema.sql para tener un origen con la
-- forma que se espera en producción.
--
-- Los tipos son los del PHP (ALTER al vuelo de legacy/planificador/src/api/
-- viajes.php:138-141) o los deducidos en el README. unidades.operador_id va
-- sin FK: en producción probablemente no la tiene (README, R5), y así una
-- prueba puede dejar un operador_id huérfano (R14 d).
-- ============================================================================

SET NAMES utf8mb4;

CREATE TABLE IF NOT EXISTS operadores (
  id          INT(10) UNSIGNED NOT NULL AUTO_INCREMENT,
  cliente_id  INT(10) UNSIGNED NOT NULL,
  nombre      VARCHAR(150)     NOT NULL,
  telefonos   VARCHAR(255)     NULL DEFAULT NULL,
  activo      TINYINT(1)       NOT NULL DEFAULT 1,
  created_at  DATETIME         NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at  DATETIME         NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  PRIMARY KEY (id),
  KEY idx_operadores_cliente_activo (cliente_id, activo),
  CONSTRAINT fk_operadores_cliente
    FOREIGN KEY (cliente_id) REFERENCES clientes (id)
    ON DELETE CASCADE ON UPDATE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

ALTER TABLE clientes
  ADD COLUMN permite_viajes_simultaneos TINYINT(1) NOT NULL DEFAULT 0;

ALTER TABLE despachos
  ADD COLUMN planificador_creado_at DATETIME NULL DEFAULT NULL,
  ADD COLUMN planificador_editado_at DATETIME NULL DEFAULT NULL,
  ADD COLUMN planificador_editado_por_usuario_id INT(10) UNSIGNED NULL DEFAULT NULL,
  ADD COLUMN planificador_campos_editados TEXT NULL DEFAULT NULL,
  ADD COLUMN eliminado_por_usuario_id INT UNSIGNED NULL,
  ADD COLUMN eliminado_motivo VARCHAR(255) NULL;

ALTER TABLE directorio_monitoreo
  ADD COLUMN legacy_key VARCHAR(190) NULL DEFAULT NULL;

ALTER TABLE tramos_catalogo
  ADD COLUMN origen_tipo VARCHAR(20) NOT NULL DEFAULT 'manual',
  ADD COLUMN ultima_vez_usada DATETIME NULL DEFAULT NULL;

ALTER TABLE unidades
  ADD COLUMN operador_id INT(10) UNSIGNED NULL DEFAULT NULL,
  ADD KEY idx_unidades_operador (operador_id);

-- Datos solo si ya está el seed (02_seed.sql): sin él no hay clientes.
INSERT INTO operadores (id, cliente_id, nombre, telefonos, activo)
SELECT 1, id, 'Juan Pérez Martínez', '4421234567', 1 FROM clientes WHERE id = 1
UNION ALL
SELECT 2, id, 'Carlos Ramírez Vega', '4775550101', 1 FROM clientes WHERE id = 2;

UPDATE unidades SET operador_id = 1 WHERE id = 1;
UPDATE unidades SET operador_id = 2 WHERE id = 3;
