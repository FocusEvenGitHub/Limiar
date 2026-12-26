//! HTTP só neste computador. Exige um cabeçalho próprio e `Host` local: um site aberto no navegador não consegue usá-lo.
use http_body_util::Full;
use hyper::{
    Method, Request, Response,
    body::{Bytes, Incoming},
    header,
    server::conn::http1,
    service::service_fn,
};
use hyper_util::rt::{TokioIo, TokioTimer};
use reqwest::Url;
use serde_json::{Value, json};
use std::{collections::HashMap, convert::Infallible, sync::Arc, time::Duration};
use tokio::net::TcpListener;

use crate::{
    Fault, Result,
    game::Queue,
    service::{Service, Who},
};

pub async fn serve(listener: TcpListener, service: Arc<Service>) {
    loop {
        let stream = match listener.accept().await {
            Ok((stream, _)) => stream,
            // Falta momentânea de descritores: esperar evita girar sem parar.
            Err(_) => {
                tokio::time::sleep(Duration::from_millis(100)).await;
                continue;
            }
        };
        let service = service.clone();
        tokio::spawn(async move {
            let answer = service_fn(move |request| {
                let service = service.clone();
                async move { Ok::<_, Infallible>(respond(&service, request).await) }
            });
            let _ = http1::Builder::new()
                .timer(TokioTimer::new())
                .header_read_timeout(Duration::from_secs(10))
                .serve_connection(TokioIo::new(stream), answer)
                .await;
        });
    }
}

async fn respond(service: &Service, request: Request<Incoming>) -> Response<Full<Bytes>> {
    let (status, body) = match route(service, &request).await {
        Ok(value) => (200, value),
        Err(fault) => (fault.status(), fault.json()),
    };
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::CACHE_CONTROL, "no-store")
        .body(Full::new(Bytes::from(body.to_string())))
        .expect("cabeçalhos constantes")
}

fn local(request: &Request<Incoming>) -> bool {
    let headers = request.headers();
    let host = headers.get(header::HOST).and_then(|h| h.to_str().ok()).unwrap_or("");
    let host = host.rsplit_once(':').map_or(host, |(host, _)| host);
    matches!(host, "127.0.0.1" | "localhost" | "[::1]")
        && headers.contains_key("x-limiar")
        && !headers.contains_key(header::ORIGIN)
}

async fn route(service: &Service, request: &Request<Incoming>) -> Result<Value> {
    if !local(request) {
        return Err(Fault::Invalid(
            "Pedido recusado: só o Limiar, neste computador, usa este serviço.".into(),
        ));
    }
    let query = request.uri().query().unwrap_or("");
    let url = Url::parse(&format!("http://local/?{query}"))
        .map_err(|_| Fault::Invalid("Pedido inválido.".into()))?;
    let params: HashMap<_, _> = url.query_pairs().collect();
    let param = |name: &str| params.get(name).map_or("", |value| value.as_ref());
    let who = || Who::new(param("riotId"), param("server"));
    match (request.method(), request.uri().path()) {
        (&Method::GET, "/v1/status") => Ok(service.status()),
        (&Method::GET, "/v1/profile") => service.profile(&who()?).await,
        (&Method::DELETE, "/v1/profile") => service.forget(&who()?).await,
        (&Method::GET, "/v1/matches") => {
            let queue = match param("queue") {
                "" => None,
                name => Some(
                    serde_json::from_value::<Queue>(json!(name))
                        .map_err(|_| Fault::Invalid("Fila desconhecida.".into()))?,
                ),
            };
            service.matches(&who()?, queue, param("count").parse().unwrap_or(5)).await
        }
        (&Method::GET, "/v1/match") => Ok(json!(service.timeline(&who()?, param("id")).await?)),
        _ => Err(Fault::NotFound("Endereço desconhecido.")),
    }
}
