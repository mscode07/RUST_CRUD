

use axum::{Json, Router, debug_handler, routing::{get, post}};

#[tokio:: main]
async fn main(){
    let app = Router::new()
    .route("/", get(vehical_get))
    .route("/vehical",post(vehical_post));
let address = "0.0.0.0:3000";
let listener=tokio::net::TcpListener::bind(address).await.unwrap();
axum::serve(listener, app).await.unwrap();
}



#[derive(Debug,serde::Serialize)]
struct Vehical{
    manufacurer:String,
    model:String,
    yeaer: u32,
    id: String
}

#[debug_handler]
 async fn vehical_get()->Json<Vehical>{
    println!("Caller is hitting here");
    Json::from(Vehical{
        manufacurer: "Doge".to_string(),
        model:"RAM 1500".to_string(),
        yeaer:2021,
        id: uuid::Uuid::new_v4().to_string()
    })
    
 }
async fn vehical_post()->&'static str{
    "Vehical Created"
}