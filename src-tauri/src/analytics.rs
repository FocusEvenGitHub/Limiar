//! Repassa a consulta da Análise ao `gateway` deste computador. Não conhece a Riot, a chave nem as contas do Limiar.
use serde_json::{Value, json};
use std::{collections::HashMap, time::Duration};
use tauri::State;

const GATEWAY: &str = "http://127.0.0.1:1422/v1/";

pub struct Gateway(reqwest::Client);

impl Gateway {
    pub fn new() -> reqwest::Result<Self> {
        // Sem proxy: o endereço é sempre deste computador.
        let http = reqwest::Client::builder().no_proxy().timeout(Duration::from_secs(60)).build()?;
        Ok(Self(http))
    }
}

/// O erro segue no formato do `gateway`: `code`, `message` e `retryAfter`.
#[tauri::command]
pub async fn analytics(
    path: String,
    params: HashMap<String, String>,
    forget: bool,
    gateway: State<'_, Gateway>,
) -> Result<Value, Value> {
    if !["status", "profile", "matches", "match"].contains(&path.as_str()) {
        return Err(json!({ "code": "invalid", "message": "Consulta desconhecida." }));
    }
    let off =
        |_| json!({ "code": "off", "message": "O serviço da Análise não está rodando neste computador." });
    let url = format!("{GATEWAY}{path}");
    let request = if forget { gateway.0.delete(url) } else { gateway.0.get(url) };
    let response = request.query(&params).header("x-limiar", "1").send().await.map_err(off)?;
    let ok = response.status().is_success();
    let body: Value = serde_json::from_slice(&response.bytes().await.map_err(off)?)
        .map_err(|_| json!({ "code": "off", "message": "Outro programa está usando a porta da Análise." }))?;
    if ok { Ok(body) } else { Err(body) }
}
