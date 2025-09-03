use warp::Filter;

#[tokio::main]
async fn main() {
    // GET /hello/warp => 200 OK with body "Hello, warp!"
    let hello = warp::path!("hello" / String)
        .map(|name| format!("Hello, {}!", name));

    // GET /teapot => 418 I'm a teapot
    let teapot = warp::path("teapot")
        .map(warp::reply)
        .map(|reply| warp::reply::with_status(reply, warp::http::StatusCode::IM_A_TEAPOT));

    let routes = hello.or(teapot);

    warp::serve(routes)
        .run(([0, 0, 0, 0], 3030))
        .await;
}