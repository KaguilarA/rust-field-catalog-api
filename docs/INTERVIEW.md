# Entrevista: Field Catalog API

Muestra un flujo completo con requests.http y después sigue routes/<recurso>/routes.rs → controllers/<recurso>/controller.rs → services/<recurso>/service.rs → repositories/<recurso>/repository.rs.

## ¿Por qué SqlitePool y no Mutex<Connection>?

El pool se clona como un handle de coste bajo. SQLx ejecuta SQLite en sus workers, sin bloquear los threads asíncronos de Tokio con una conexión síncrona protegida por Mutex.

## ¿Cómo evitas inyección SQL?

Todas las sentencias SQL son strings estáticos; los valores del cliente usan bind. SQLx 0.9 exige SqlSafeStr y no se utiliza ninguna excepción para SQL dinámico.

## ¿Por qué una transacción de lectura?

El conteo y los elementos de una página comparten snapshot. Así una escritura concurrente no modifica el total entre ambas lecturas.

## ¿Son favoritos por usuario?

No. Es un único workspace local de demostración; para múltiples usuarios añadiría autenticación y owner_id en la clave de favoritos.

## ¿Dónde se ve Rust?

DTOs con derives de Serde, tipos explícitos, ownership al consumir y validar entradas, referencias prestadas al pool, Result con conversión From, handlers async sobre Tokio y estado clonable. Los tests ejecutan el Router sin abrir un puerto.

## ¿Cómo se aplica MVC en una API Rust?

`models` contiene las entidades del dominio y los datos leídos de SQLite. `controllers` adapta HTTP a casos de uso de `services`; las reglas y validaciones viven en esa capa. `views` transforma el resultado en JSON y conserva los nombres del contrato público. `routes` únicamente registra endpoints. `repositories` encapsula SQL y devuelve modelos, sin construir respuestas JSON.

Los `mod.rs` declaran módulos de Rust. No simulan herencia de clases ni añaden un segundo framework: el servidor sigue siendo el mismo Router de Axum con SQLx/SQLite.
