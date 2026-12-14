CREATE TABLE `cli_sint` (
  `id` int(10) UNSIGNED NOT NULL,
  `nombre` varchar(150) NOT NULL,
  `correo` varchar(190) DEFAULT NULL,
  `creado` timestamp NULL DEFAULT current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `via_sint` (
  `id` int(10) UNSIGNED NOT NULL,
  `cli_id` int(10) UNSIGNED NOT NULL,
  `folio` varchar(100) NOT NULL DEFAULT '',
  `js` longtext CHARACTER SET utf8mb4 COLLATE utf8mb4_bin DEFAULT NULL CHECK (json_valid(`js`))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci COMMENT='V';

CREATE TABLE `vacia_sint` (
  `a` int(10) UNSIGNED NOT NULL,
  `b` varchar(20) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

ALTER TABLE `cli_sint`
  ADD PRIMARY KEY (`id`),
  ADD UNIQUE KEY `uq_cli_sint_correo` (`correo`);

ALTER TABLE `vacia_sint`
  ADD PRIMARY KEY (`a`,`b`);

ALTER TABLE `via_sint`
  ADD PRIMARY KEY (`id`),
  ADD KEY `idx_via_sint_cli` (`cli_id`);

ALTER TABLE `cli_sint`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT;

ALTER TABLE `via_sint`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT;

ALTER TABLE `via_sint`
  ADD CONSTRAINT `fk_vs_cli` FOREIGN KEY (`cli_id`) REFERENCES `cli_sint` (`id`) ON DELETE CASCADE;
