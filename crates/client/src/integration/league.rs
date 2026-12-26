//! Ponto de encaixe da integração real. Não procura, lê nem contata o cliente da Riot.
//! Só pode ganhar comportamento depois dos portões em `docs/API_CAPABILITIES.md`.
use tokio::sync::mpsc;

use super::{Capability, ClientProvider, Command, Status};
use crate::{
    collection::{Collection, News, Profile, Tournament},
    core::{AppError, BoxFuture, Result, Signal, Snapshot},
    store::Store,
};

pub struct LeagueProvider;

fn denied<T: Send + 'static>() -> BoxFuture<'static, Result<T>> {
    Box::pin(async {
        Err(AppError::unavailable("A integração real aguarda autorização e não está habilitada."))
    })
}

impl ClientProvider for LeagueProvider {
    fn connect(&self) -> mpsc::Receiver<Signal> {
        mpsc::channel(1).1
    }
    fn snapshot(&self) -> BoxFuture<'_, Result<Snapshot>> {
        denied()
    }
    fn execute(&self, _: Command) -> BoxFuture<'_, Result<()>> {
        denied()
    }
    fn profile(&self) -> BoxFuture<'_, Result<Profile>> {
        denied()
    }
    fn collection(&self) -> BoxFuture<'_, Result<Collection>> {
        denied()
    }
    fn clash(&self) -> BoxFuture<'_, Result<Vec<Tournament>>> {
        denied()
    }
    fn news(&self) -> BoxFuture<'_, Result<Vec<News>>> {
        denied()
    }
    fn store(&self) -> BoxFuture<'_, Result<Store>> {
        denied()
    }
    fn capabilities(&self) -> Vec<Capability> {
        vec![Capability {
            name: "Cliente oficial",
            status: Status::Unsupported,
            note: "Aguardando registro e autorização da Riot.",
        }]
    }
}
