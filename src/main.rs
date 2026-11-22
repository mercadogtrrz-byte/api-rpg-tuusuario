use rpg_api::crear_app;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let escucha = tokio::net::TcpListener::bind("0.0.0.0:7878").await?;
    println!("Servidor listo en el puerto 7878");
    axum::serve(escucha, crear_app()).await
}
