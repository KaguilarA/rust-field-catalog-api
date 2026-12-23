# Decisiones de Field Catalog API

## MVC por recurso

Estado: adoptada. Cada recurso mantiene routes, controllers, services, repositories, models, interfaces y views. Los mod.rs declaran módulos; no centralizan toda la lógica. Las vistas son JSON y no plantillas HTML. Esta estructura conserva el scaffold del propietario y permite revisar un contrato de extremo a extremo.

## Axum, Tokio y SQLx/SQLite

Estado: adoptada. El Router es único y los handlers async usan un pool clonable. SQLite evita administrar un servidor externo para la demo y ofrece persistencia, restricciones y transacciones reales. Se acepta un único workspace sin aislamiento de usuarios.

## Regla específica del producto

Estado: implementada. La búsqueda cuenta y pagina dentro de una transacción de lectura. instr trata % y _ literalmente; lower de SQLite normaliza solo ASCII.

## Contratos y evolución

Estado: adoptada. Se conservan rutas, formatos JSON y migraciones al reorganizar código. Un cambio futuro debe coordinar interfaces, servicios, vistas, OpenAPI y pruebas. El frontend se integra por HTTP, sin dependencias de archivos entre repositorios.

[Arquitectura](ARCHITECTURE.md) · [Modelo de datos](DATA_MODEL.md) · [Entrevista](INTERVIEW.md)
