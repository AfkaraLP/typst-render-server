use std::sync::LazyLock;

use actix_web::{App, HttpResponse, HttpServer, Responder, post};
use std::sync::Mutex;

use crate::libtyp::TypstWorld;

mod libtyp;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let port = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "8080".to_string())
        .parse::<u16>()
        .expect("Port has to valid u16. (e.g. 8067)");
    eprintln!("listening on http://localhost:{port}");
    HttpServer::new(|| App::new().service(render))
        .bind(("127.0.0.1", port))?
        .run()
        .await
}

static WORLD: LazyLock<Mutex<TypstWorld>> = LazyLock::new(|| Mutex::new(TypstWorld::init()));

// TODO: make pixel_per_pt dynamic route.
#[post("/render-highres")]
async fn render(req_body: String) -> impl Responder {
    let mut world = WORLD.lock().unwrap();
    let Ok(pixmap) = world.render_typst(&req_body, 4.0) else {
        return HttpResponse::InternalServerError().body("Failed to render Typst");
    };
    drop(world);
    let Ok(png) = pixmap.encode_png() else {
        return HttpResponse::InternalServerError().body("Failed to encode as png");
    };

    HttpResponse::Ok().content_type("image/png").body(png)
}
