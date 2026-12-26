//! Serviço local da Análise. Guarda a chave da Riot, os limites e o cache; o aplicativo só fala com ele.
//!
//! - `LIMIAR_SOURCE`: `demo` (padrão) ou `riot`. A segunda exige `RIOT_API_KEY` e a lista de docs/RIOT_API.md.
//! - `LIMIAR_GATEWAY`: endereço local, por padrão 127.0.0.1:1422.
//! - `LIMIAR_ANALYTICS_DIR`: pasta do cache. Sem ela, o cache dura até o serviço parar.
use limiar_analytics::{
    cache::Cache,
    demo::Demo,
    riot::{Riot, Source},
    server::serve,
    service::Service,
};
use std::{env, error::Error, net::SocketAddr, path::PathBuf, sync::Arc};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let addr: SocketAddr = env::var("LIMIAR_GATEWAY").unwrap_or_else(|_| "127.0.0.1:1422".into()).parse()?;
    if !addr.ip().is_loopback() {
        return Err("LIMIAR_GATEWAY precisa ser um endereço deste computador, como 127.0.0.1:1422.".into());
    }
    let source = match env::var("LIMIAR_SOURCE").as_deref() {
        Ok("riot") => {
            let key = env::var("RIOT_API_KEY").map_err(|_| "LIMIAR_SOURCE=riot exige RIOT_API_KEY.")?;
            Source::Riot(Riot::new(&key).map_err(|e| e.json()["message"].to_string())?)
        }
        Ok("demo") | Err(_) => Source::Demo(Demo::default()),
        Ok(_) => return Err("LIMIAR_SOURCE aceita demo ou riot.".into()),
    };
    let name = source.name();
    let cache = match env::var_os("LIMIAR_ANALYTICS_DIR").map(PathBuf::from) {
        Some(dir) => {
            std::fs::create_dir_all(&dir)?;
            // Um arquivo por fonte: dado inventado e dado real nunca dividem o mesmo banco.
            Cache::open(&dir.join(format!("analytics-{name}.db")))
        }
        None => Cache::in_memory(),
    };
    let service =
        cache.and_then(|cache| Service::new(source, cache)).map_err(|e| e.json()["message"].to_string())?;
    let listener = TcpListener::bind(addr).await?;
    println!("análise em http://{addr}, fonte {name}");
    serve(listener, Arc::new(service)).await;
    Ok(())
}
