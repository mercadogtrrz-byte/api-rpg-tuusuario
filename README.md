API REST de un Juego de Rol en Rust

Descripción

Este proyecto consiste en una API REST desarrollada en Rust para administrar los elementos principales de un juego de rol (RPG). Permite crear personajes, consultar información, administrar inventarios y realizar combates.

Tecnologías utilizadas

- Rust, edición 2024.
- Axum para la creación de rutas HTTP.
- Tokio para la ejecución asíncrona.
- Serde y Serde JSON para manejar datos JSON.
- Arc y Mutex para compartir y proteger los datos en memoria.

Funcionalidades

- Comprobar el estado del servidor.
- Crear personajes.
- Listar personajes.
- Consultar personajes por identificador.
- Consultar el estado de un personaje.
- Agregar objetos al inventario.
- Realizar combates entre personajes.

Rutas de la API

Método| Ruta| Descripción
GET| "/salud"| Verifica el servidor
POST| "/personajes"| Crea un personaje
GET| "/personajes"| Lista los personajes
GET| "/personajes/{id}"| Consulta un personaje
GET| "/personajes/{id}/estado"| Consulta su estado
POST| "/personajes/{id}/inventario"| Agrega un objeto
POST| "/combate/{atacante_id}/{objetivo_id}"| Realiza un combate

Ejecución del proyecto

Para iniciar el servidor, ejecutar:

cargo run

El servidor estará disponible en el puerto "7878".

Pruebas

Para ejecutar las pruebas:

cargo test

El proyecto cuenta con 15 pruebas unitarias y 6 pruebas de integración.

Para verificar el formato:

cargo fmt --check

Para revisar advertencias:

cargo clippy -- -D warnings

Almacenamiento de datos

Los datos se almacenan temporalmente en memoria utilizando "Arc<Mutex<HashMap<...>>>". Por lo tanto, la información se pierde cuando se detiene el servidor.

Autor

Anggel Tadeo Mercado Gutiérrez
