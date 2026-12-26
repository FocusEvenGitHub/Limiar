//! Limites da Riot, por servidor (`host`) e por método. Começa no menor limite publicado e passa a seguir as respostas.
use std::{
    collections::{HashMap, VecDeque},
    sync::{Mutex, MutexGuard},
    time::Duration,
};
use tokio::time::{Instant, sleep};

use crate::{Fault, Result};

/// Os termos limitam a chave de desenvolvimento a 10 a cada 10 s; o portal, a 100 a cada 2 min.
const START: &[(usize, Duration)] = &[(10, Duration::from_secs(10)), (100, Duration::from_secs(120))];
/// Folga para o tempo de rede: a janela da Riot é contada na chegada, não na saída.
const MARGIN: Duration = Duration::from_millis(250);
/// Espera curta acontece aqui; a longa volta para a tela, que mostra a contagem.
const PATIENCE: Duration = Duration::from_secs(3);

#[derive(Default)]
struct Bucket {
    limits: Vec<(usize, Duration)>,
    calls: VecDeque<Instant>,
    blocked: Option<Instant>,
}

impl Bucket {
    fn wait(&mut self, now: Instant) -> Duration {
        let longest = self.limits.iter().map(|l| l.1).max().unwrap_or_default() + MARGIN;
        while self.calls.front().is_some_and(|call| *call + longest <= now) {
            self.calls.pop_front();
        }
        let free = self.limits.iter().filter_map(|(max, per)| {
            self.calls.len().checked_sub(*max).map(|oldest| self.calls[oldest] + *per + MARGIN)
        });
        free.chain(self.blocked).max().map_or(Duration::ZERO, |until| until.saturating_duration_since(now))
    }

    /// `count` cobre chamadas que este processo não viu, como as de antes de reiniciar.
    fn learn(&mut self, limits: Option<&str>, count: Option<&str>, now: Instant) {
        if let Some(limits) = limits.map(parse).filter(|l| !l.is_empty()) {
            self.limits = limits;
        }
        for (count, per) in count.map(parse).unwrap_or_default() {
            let seen = self.calls.iter().filter(|call| **call + per > now).count();
            self.calls.extend(std::iter::repeat_n(now, count.saturating_sub(seen)));
        }
    }
}

/// `"20:1,100:120"`: chamadas por segundos. Partes inválidas são ignoradas.
fn parse(text: &str) -> Vec<(usize, Duration)> {
    let pair = |part: &str| {
        let (max, seconds) = part.split_once(':')?;
        Some((max.trim().parse().ok()?, Duration::from_secs(seconds.trim().parse().ok()?)))
    };
    text.split(',').filter_map(pair).filter(|(max, per)| *max > 0 && !per.is_zero()).collect()
}

/// Cabeçalhos de limite de uma resposta.
#[derive(Default)]
pub struct Headers<'a> {
    pub app: Option<&'a str>,
    pub app_count: Option<&'a str>,
    pub method: Option<&'a str>,
    pub method_count: Option<&'a str>,
}

#[derive(Default)]
pub struct Limiter(Mutex<HashMap<(&'static str, &'static str), Bucket>>);

impl Limiter {
    fn buckets(&self) -> MutexGuard<'_, HashMap<(&'static str, &'static str), Bucket>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Reserva uma chamada ou diz quantos segundos faltam.
    pub async fn acquire(&self, host: &'static str, method: &'static str) -> Result<()> {
        loop {
            let wait = {
                let (mut buckets, now) = (self.buckets(), Instant::now());
                let app = buckets
                    .entry((host, ""))
                    .or_insert_with(|| Bucket { limits: START.to_vec(), ..Bucket::default() })
                    .wait(now);
                let wait = app.max(buckets.entry((host, method)).or_default().wait(now));
                if wait.is_zero() {
                    for key in ["", method] {
                        buckets.entry((host, key)).or_default().calls.push_back(now);
                    }
                    return Ok(());
                }
                wait
            };
            if wait > PATIENCE {
                return Err(Fault::Limited(wait.as_secs() + 1));
            }
            sleep(wait).await;
        }
    }

    pub fn learn(&self, host: &'static str, method: &'static str, headers: &Headers) {
        let (mut buckets, now) = (self.buckets(), Instant::now());
        buckets.entry((host, "")).or_default().learn(headers.app, headers.app_count, now);
        buckets.entry((host, method)).or_default().learn(headers.method, headers.method_count, now);
    }

    /// Depois de um 429. Só o limite da aplicação para o servidor inteiro.
    pub fn block(&self, host: &'static str, method: &'static str, whole: bool, seconds: u64) {
        let until = Instant::now() + Duration::from_secs(seconds);
        self.buckets().entry((host, if whole { "" } else { method })).or_default().blocked = Some(until);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headers_are_parsed_and_garbage_is_ignored() {
        let s = Duration::from_secs;
        assert_eq!(parse("20:1,100:120"), [(20, s(1)), (100, s(120))]);
        assert!(parse("abc,0:10,5:0,:,9").is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn starts_at_the_smallest_limit_and_reports_long_waits() {
        let limiter = Limiter::default();
        for _ in 0..10 {
            limiter.acquire("br1", "a").await.unwrap();
        }
        assert_eq!(limiter.acquire("br1", "a").await, Err(Fault::Limited(11)));
        limiter.acquire("americas", "a").await.unwrap(); // outro servidor, outra conta
        tokio::time::advance(Duration::from_secs(11)).await;
        limiter.acquire("br1", "a").await.unwrap();
    }

    #[tokio::test(start_paused = true)]
    async fn follows_headers_counts_and_blocks() {
        let limiter = Limiter::default();
        let headers = Headers { app: Some("100:10"), app_count: Some("99:10"), ..Headers::default() };
        limiter.learn("br1", "a", &headers);
        limiter.acquire("br1", "a").await.unwrap();
        assert!(limiter.acquire("br1", "a").await.is_err(), "a contagem da Riot vale mais que a nossa");
        limiter.block("kr", "a", false, 30);
        assert_eq!(limiter.acquire("kr", "a").await, Err(Fault::Limited(31)));
        limiter.acquire("kr", "b").await.unwrap();
        limiter.block("kr", "a", true, 30);
        assert!(limiter.acquire("kr", "b").await.is_err());
    }
}
