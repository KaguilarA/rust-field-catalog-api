# Contrato HTTP de Field Catalog API

La especificación versionada es [openapi.json](../openapi.json); también se sirve en `GET /openapi.json`. Los ejemplos para REST Client están en [requests.http](../requests.http). Los controladores y pruebas son la referencia del comportamiento ejecutado; una discrepancia debe corregirse junto con el contrato.

## Operaciones declaradas

| Método y ruta            | Parámetros declarados            | Respuestas declaradas                                  |
| ------------------------ | -------------------------------- | ------------------------------------------------------ |
| `GET /health`            | —                                | `200`                                                  |
| `GET /openapi.json`      | —                                | `200`                                                  |
| `GET /products`          | `q`, `skip`, `limit`, `category` | `200`, `400`, `404`, `409`, `413`, `415`, `422`, `500` |
| `POST /products`         | —                                | `201`, `400`, `404`, `409`, `413`, `415`, `422`, `500` |
| `GET /products/search`   | `q`, `skip`, `limit`, `category` | `200`, `400`, `404`, `409`, `413`, `415`, `422`, `500` |
| `GET /products/{id}`     | `id` (requerido)                 | `200`, `400`, `404`, `409`, `413`, `415`, `422`, `500` |
| `PUT /products/{id}`     | `id` (requerido)                 | `200`, `400`, `404`, `409`, `413`, `415`, `422`, `500` |
| `DELETE /products/{id}`  | `id` (requerido)                 | `204`, `400`, `404`, `409`, `413`, `415`, `422`, `500` |
| `GET /favorites`         | —                                | `200`, `400`, `404`, `409`, `413`, `415`, `422`, `500` |
| `PUT /favorites/{id}`    | `id` (requerido)                 | `204`, `400`, `404`, `409`, `413`, `415`, `422`, `500` |
| `DELETE /favorites/{id}` | `id` (requerido)                 | `204`, `400`, `404`, `409`, `413`, `415`, `422`, `500` |

Los cuerpos y schemas completos se encuentran en OpenAPI. La tabla enumera respuestas declaradas, no todos los fallos posibles de infraestructura.

## Errores y frontera HTTP

El formato común es `{"error":{"code":"...","message":"..."}}`. Los extractores JSON/query convierten sus errores a ese formato. El cuerpo JSON está limitado a 32 KiB. Consulta [middlewares](../src/middlewares/readme.md), [ApiError](../src/errors/api_error.rs) y las pruebas de transporte.

Esta demo no incluye autenticación ni autorización por usuario. No atribuyas a CORS un control de acceso para clientes que no sean navegador.

## Integración móvil

La búsqueda cuenta y pagina dentro de una transacción de lectura. instr trata % y _ literalmente; lower de SQLite normaliza solo ASCII.

[Guía de integración](INTEGRATION.md) · [Datos](DATA_MODEL.md)
