-- phpMyAdmin SQL Dump
-- version 5.2.2
-- https://www.phpmyadmin.net/
--
-- Servidor: 127.0.0.1:3306
-- Tiempo de generación: 14-12-2026 a las 10:00:00
-- Versión del servidor: 12.3.4-MariaDB-log
-- Versión de PHP: 8.2.0
--
-- Volcado INVENTADO para la prueba de R1 de migracion-esquema-produccion
-- (api/tests/produccion_volcado.rs). Tiene la forma de un volcado de phpMyAdmin,
-- pero ningún dato es real: los valores llevan el texto MARCADOR-SINTETICO, que
-- no debe salir de scripts/estructura-produccion por ningún lado.

SET SQL_MODE = "NO_AUTO_VALUE_ON_ZERO";
START TRANSACTION;
SET time_zone = "+00:00";


/*!40101 SET @OLD_CHARACTER_SET_CLIENT=@@CHARACTER_SET_CLIENT */;
/*!40101 SET @OLD_CHARACTER_SET_RESULTS=@@CHARACTER_SET_RESULTS */;
/*!40101 SET @OLD_COLLATION_CONNECTION=@@COLLATION_CONNECTION */;
/*!40101 SET NAMES utf8mb4 */;

--
-- Base de datos: `base_sintetica`
--

DELIMITER $$
--
-- Procedimientos
--
CREATE DEFINER=`usuario_inventado`@`localhost` PROCEDURE `migrar_sintetico` ()   BEGIN
ALTER TABLE `cli_sint` ADD COLUMN `marcador_procedure` INT NULL;
CREATE TABLE `tabla_del_procedure` (`id` int NOT NULL);
    INSERT INTO `cli_sint` (`nombre`) VALUES ('MARCADOR-SINTETICO procedure');
END$$

DELIMITER ;

-- --------------------------------------------------------

--
-- Estructura de tabla para la tabla `cli_sint`
--

CREATE TABLE `cli_sint` (
  `id` int(10) UNSIGNED NOT NULL,
  `nombre` varchar(150) NOT NULL,
  `correo` varchar(190) DEFAULT NULL,
  `creado` timestamp NULL DEFAULT current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

--
-- Volcado de datos para la tabla `cli_sint`
--

INSERT INTO `cli_sint` (`id`, `nombre`, `correo`, `creado`) VALUES
(1, 'MARCADOR-SINTETICO uno', 'marcador.uno@example.com', '2026-12-01 10:00:00'),
(2, 'MARCADOR-SINTETICO\nCREATE TABLE `x` (\n  `y` int\n);', 'marcador.dos@example.com', NULL),
(3, 'MARCADOR-SINTETICO;', NULL, NULL);

-- --------------------------------------------------------

--
-- Estructura de tabla para la tabla `via_sint`
--

CREATE TABLE `via_sint` (
  `id` int(10) UNSIGNED NOT NULL,
  `cli_id` int(10) UNSIGNED NOT NULL,
  `folio` varchar(100) NOT NULL DEFAULT '',
  `js` longtext CHARACTER SET utf8mb4 COLLATE utf8mb4_bin DEFAULT NULL CHECK (json_valid(`js`))
) ENGINE=InnoDB AUTO_INCREMENT=5 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci COMMENT='V';

--
-- Volcado de datos para la tabla `via_sint`
--

INSERT INTO `via_sint` (`id`, `cli_id`, `folio`, `js`) VALUES
(1, 1, 'MARCADOR-SINTETICO-F1', '{\"nota\": \"MARCADOR-SINTETICO\"}'),
(4, 2, 'MARCADOR-SINTETICO-F4', NULL);

--
-- Disparadores `via_sint`
--
DELIMITER $$
CREATE TRIGGER `trg_via_sint` BEFORE INSERT ON `via_sint` FOR EACH ROW SET NEW.folio = 'MARCADOR'
$$
DELIMITER ;

-- --------------------------------------------------------

--
-- Estructura de tabla para la tabla `vacia_sint`
--

CREATE TABLE `vacia_sint` (
  `a` int(10) UNSIGNED NOT NULL,
  `b` varchar(20) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

--
-- Índices para tablas volcadas
--

--
-- Indices de la tabla `cli_sint`
--
ALTER TABLE `cli_sint`
  ADD PRIMARY KEY (`id`),
  ADD UNIQUE KEY `uq_cli_sint_correo` (`correo`);

--
-- Indices de la tabla `vacia_sint`
--
ALTER TABLE `vacia_sint`
  ADD PRIMARY KEY (`a`,`b`);

--
-- Indices de la tabla `via_sint`
--
ALTER TABLE `via_sint`
  ADD PRIMARY KEY (`id`),
  ADD KEY `idx_via_sint_cli` (`cli_id`);

--
-- AUTO_INCREMENT de las tablas volcadas
--

--
-- AUTO_INCREMENT de la tabla `cli_sint`
--
ALTER TABLE `cli_sint`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=4;

--
-- AUTO_INCREMENT de la tabla `via_sint`
--
ALTER TABLE `via_sint`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT;

--
-- Restricciones para tablas volcadas
--

--
-- Filtros para la tabla `via_sint`
--
ALTER TABLE `via_sint`
  ADD CONSTRAINT `fk_vs_cli` FOREIGN KEY (`cli_id`) REFERENCES `cli_sint` (`id`) ON DELETE CASCADE;
COMMIT;

/*!40101 SET CHARACTER_SET_CLIENT=@OLD_CHARACTER_SET_CLIENT */;
/*!40101 SET CHARACTER_SET_RESULTS=@OLD_CHARACTER_SET_RESULTS */;
/*!40101 SET COLLATION_CONNECTION=@OLD_COLLATION_CONNECTION */;
