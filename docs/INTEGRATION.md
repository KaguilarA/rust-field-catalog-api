# Integración con React Native

La app [rn-field-catalog](https://github.com/KaguilarA/rn-field-catalog) y esta API son repositorios independientes. La app actual no está conectada automáticamente al backend. Punto de entrada móvil: [src/api/catalog/products.api.ts](https://github.com/KaguilarA/rn-field-catalog/blob/main/src/api/catalog/products.api.ts).

## Adaptación necesaria

La búsqueda cuenta y pagina dentro de una transacción de lectura. instr trata % y _ literalmente; lower de SQLite normaliza solo ASCII.

La URL pública de DummyJSON se cambia en el adaptador HTTP del catálogo. Mantén q/skip/limit y la validación de products/total. Adoptar favoritos remotos requiere sustituir explícitamente su fuente local y tratar fallos de red.

## Red de desarrollo

| Cliente                   | Dirección de ejemplo               |
| ------------------------- | ---------------------------------- |
| Web en el mismo equipo    | `http://127.0.0.1:3101`            |
| Android Emulator habitual | `http://10.0.2.2:3101`             |
| Teléfono físico           | IP LAN del ordenador y puerto 3101 |

Para teléfono, el proceso debe escuchar en una interfaz alcanzable y el firewall permitir el puerto. BIND_ADDRESS controla esa escucha; CORS_ORIGIN debe coincidir con el origen web exacto. Estas opciones no crean autenticación. No guardes secretos en variables públicas de Expo.

[Contrato HTTP](API.md) · [Seguridad](../SECURITY.md)
