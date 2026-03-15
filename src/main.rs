use axum::{Router, routing::{get, post}};

#[tokio::main]
async fn main(){
    let router01 = Router::new()
    .route("/",get(|| async{"Hello World" }))
    .route("/", post(add_vehical));

    let address= "0.0.0.0:3000";
    let listener=tokio::net::TcpListener::bind(address).await.unwrap();

    axum::serve(listener,router01).await.unwrap();
}

async fn add_vehical(){}