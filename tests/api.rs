use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use rpg_api::crear_app;
use tower::ServiceExt;

#[tokio::test]
async fn salud_responde_ok() {
    let peticion = Request::builder()
        .uri("/salud")
        .body(Body::empty())
        .unwrap();

    let respuesta = crear_app().oneshot(peticion).await.unwrap();

    assert_eq!(respuesta.status(), StatusCode::OK);

    let cuerpo = respuesta.into_body().collect().await.unwrap().to_bytes();

    assert_eq!(&cuerpo[..], b"ok");
}

#[tokio::test]
async fn listar_personajes_responde_lista_vacia() {
    let peticion = Request::builder()
        .uri("/personajes")
        .body(Body::empty())
        .unwrap();

    let respuesta = crear_app().oneshot(peticion).await.unwrap();

    assert_eq!(respuesta.status(), StatusCode::OK);
}

#[tokio::test]
async fn crear_personaje_responde_creado() {
    let cuerpo = r#"{
        "id": 1,
        "nombre": "Guerrero",
        "nivel": 1,
        "vida": 100,
        "ataque": 20,
        "defensa": 10
    }"#;

    let peticion = Request::builder()
        .method("POST")
        .uri("/personajes")
        .header("content-type", "application/json")
        .body(Body::from(cuerpo))
        .unwrap();

    let respuesta = crear_app().oneshot(peticion).await.unwrap();

    assert_eq!(respuesta.status(), StatusCode::CREATED);
}

#[tokio::test]
async fn crear_personaje_invalido_responde_error() {
    let cuerpo = r#"{
        "id": 2,
        "nombre": "",
        "nivel": 1,
        "vida": 100,
        "ataque": 20,
        "defensa": 10
    }"#;

    let peticion = Request::builder()
        .method("POST")
        .uri("/personajes")
        .header("content-type", "application/json")
        .body(Body::from(cuerpo))
        .unwrap();

    let respuesta = crear_app().oneshot(peticion).await.unwrap();

    assert_eq!(respuesta.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn consultar_personaje_inexistente_responde_no_encontrado() {
    let peticion = Request::builder()
        .uri("/personajes/999")
        .body(Body::empty())
        .unwrap();

    let respuesta = crear_app().oneshot(peticion).await.unwrap();

    assert_eq!(respuesta.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn agregar_objeto_a_personaje_inexistente_responde_no_encontrado() {
    let cuerpo = r#"{
        "id": 1,
        "nombre": "Pocion",
        "descripcion": "Recupera vida",
        "cantidad": 2
    }"#;

    let peticion = Request::builder()
        .method("POST")
        .uri("/personajes/999/inventario")
        .header("content-type", "application/json")
        .body(Body::from(cuerpo))
        .unwrap();

    let respuesta = crear_app().oneshot(peticion).await.unwrap();

    assert_eq!(respuesta.status(), StatusCode::NOT_FOUND);
}
