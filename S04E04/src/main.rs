// use hyper::{Body, Request, Response, Server, Method};
// use hyper::service::{make_service_fn, service_fn};
// use std::convert::Infallible;

// async fn handler(req: Request<Body>) -> Result<Response<Body>, Infallible> {
//     println!("{} {}", req.method(), req.uri().path());

//     let response = match (req.method(), req.uri().path()) {
//         (&Method::GET, "/") => Response::new(Body::from("Hello from localhost:3000")),
//         (&Method::POST, "/") => Response::new(Body::from("POST received")),
//         _ => {
//             let mut not_found = Response::new(Body::from("Not Found"));
//             *not_found.status_mut() = hyper::StatusCode::NOT_FOUND;
//             not_found
//         }
//     };

//     Ok(response)
// }

// #[tokio::main]
// async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
//     // let addr = ([127, 0, 0, 1], 3000).into();
//     let addr = "0.0.0.0:3000".parse().unwrap();
//     let make_svc = make_service_fn(|_conn| async {
//         Ok::<_, Infallible>(service_fn(handler))
//     });

//     let server = Server::bind(&addr).serve(make_svc);

//     println!("Listening on http://{}", addr);

//     server.await?;

//     Ok(())
// }

use std::{
    io::{BufReader, prelude::*},
    net::{TcpListener, TcpStream},
};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();

    for stream in listener.incoming() {
        let stream = stream.unwrap();

        handle_connection(stream);
    }
}

fn handle_connection(stream: TcpStream) {
    let buf_reader = BufReader::new(&stream);
    let http_request: Vec<_> = buf_reader
        .lines()
        .map(|result| result.unwrap())
        .take_while(|line| !line.is_empty())
        .collect();

    println!("Request: {http_request:#?}");
}