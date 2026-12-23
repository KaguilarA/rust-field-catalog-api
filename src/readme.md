# Mapa de código: rust-field-catalog-api

main.rs arranca el servidor. El Router conecta rutas, controladores, servicios y repositorios; las vistas presentan JSON a partir de modelos.

## Capas

- [api/](api/readme.md)
- [config/](config/readme.md)
- [controllers/](controllers/readme.md)
- [db/](db/readme.md)
- [errors/](errors/readme.md)
- [interfaces/](interfaces/readme.md)
- [lib.rs](lib.rs)
- [main.rs](main.rs)
- [middlewares/](middlewares/readme.md)
- [models/](models/readme.md)
- [repositories/](repositories/readme.md)
- [routes/](routes/readme.md)
- [services/](services/readme.md)
- [views/](views/readme.md)

## Cómo seguir una operación

Empieza en routes/product/routes.rs, sigue controllers/product/controller.rs y services/product. Revisa repositories/product para el acceso a SQLite y views/product para la respuesta.

[Índice documental](../docs/README.md) · [Reglas del propietario](../AGENTS.md)
