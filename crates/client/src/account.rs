//! Conta local: nome, senha e bloqueio de tentativas. Nada aqui tem relação com a conta da Riot.
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fmt, sync::LazyLock, time::Duration};
use tokio::time::Instant;

use crate::core::{AppError, Result};

pub type AccountId = i64;

pub const ATTEMPTS: u32 = 5;
pub const BLOCK: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Account {
    pub id: AccountId,
    pub name: String,
}

/// Senha digitada. O conteúdo só sai daqui para o Argon2.
#[derive(Clone, Deserialize)]
pub struct Password(String);

impl fmt::Debug for Password {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Password(oculta)")
    }
}

impl Password {
    pub fn new(text: impl Into<String>) -> Self {
        Self(text.into())
    }

    pub fn validate(&self) -> Result<()> {
        if (8..=128).contains(&self.0.chars().count()) {
            Ok(())
        } else {
            Err(AppError::invalid("A senha precisa ter de 8 a 128 caracteres."))
        }
    }

    /// Lento de propósito: chame fora da thread do runtime e sem segurar travas.
    pub fn hash(&self) -> Result<String> {
        Argon2::default()
            .hash_password(self.0.as_bytes())
            .map(|hash| hash.to_string())
            .map_err(|_| AppError::internal("Não foi possível proteger a senha."))
    }

    /// Sem conta, confere contra um hash qualquer: a demora não revela se o nome existe.
    pub fn matches(&self, hash: Option<&str>) -> bool {
        static NOBODY: LazyLock<String> =
            LazyLock::new(|| Password::new("ninguém usa esta senha").hash().unwrap_or_default());
        let right = PasswordHash::new(hash.unwrap_or(&NOBODY))
            .is_ok_and(|known| Argon2::default().verify_password(self.0.as_bytes(), &known).is_ok());
        right && hash.is_some()
    }
}

/// Nome como será exibido: sem espaços nas pontas nem repetidos no meio.
pub fn display_name(raw: &str) -> Result<String> {
    let name = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let valid =
        (3..=16).contains(&name.chars().count()) && name.chars().all(|c| c.is_alphanumeric() || c == ' ');
    if valid {
        Ok(name)
    } else {
        Err(AppError::invalid("O nome precisa ter de 3 a 16 letras, números ou espaços."))
    }
}

/// Dois nomes com a mesma chave são o mesmo nome.
pub fn name_key(name: &str) -> String {
    name.to_lowercase()
}

/// Erros seguidos por nome. Vive só na memória.
#[derive(Default)]
pub struct Attempts(HashMap<String, (u32, Instant)>);

impl Attempts {
    /// Conta a tentativa antes de conferir a senha: tentativas simultâneas também gastam o limite.
    pub fn begin(&mut self, key: &str) -> Result<()> {
        let now = Instant::now();
        self.0.retain(|_, (_, last)| now.duration_since(*last) < BLOCK);
        let (count, last) = self.0.entry(key.into()).or_insert((0, now));
        if *count >= ATTEMPTS {
            return Err(AppError::invalid("Muitas tentativas seguidas. Espere 30 segundos e tente de novo."));
        }
        *count += 1;
        *last = now;
        Ok(())
    }

    pub fn succeed(&mut self, key: &str) {
        self.0.remove(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_trimmed_and_compared_without_case() {
        let key = |raw| name_key(&display_name(raw).unwrap());
        assert_eq!(display_name("  Ana  Lúcia ").unwrap(), "Ana Lúcia");
        assert!(key("Ana") == key(" ana ") && key("ana") == key("ANA"));
        for bad in ["", "ab", "  ab  ", "a_b", "ana!", "dezessete letras x", "ana\u{200b}b"] {
            assert!(display_name(bad).is_err(), "{bad:?}");
        }
        assert!(display_name("dezesseis letras").is_ok());
    }

    #[test]
    fn password_is_hashed_checked_and_never_printed() {
        let password = Password::new("corr3ta-cavalo");
        let hash = password.hash().unwrap();
        assert!(hash.starts_with("$argon2id$") && !hash.contains("corr3ta"));
        assert_ne!(hash, password.hash().unwrap(), "cada hash tem o seu sal");
        assert!(password.matches(Some(&hash)));
        assert!(!Password::new("outra-senha").matches(Some(&hash)));
        assert!(!Password::new("ninguém usa esta senha").matches(None));
        assert_eq!(format!("{password:?}"), "Password(oculta)");
        assert!(
            Password::new("á".repeat(8)).validate().is_ok()
                && Password::new("a".repeat(128)).validate().is_ok()
        );
        assert!(
            Password::new("1234567").validate().is_err()
                && Password::new("a".repeat(129)).validate().is_err()
        );
    }

    #[tokio::test(start_paused = true)]
    async fn five_errors_block_the_name_for_thirty_seconds() {
        let mut attempts = Attempts::default();
        for _ in 0..ATTEMPTS {
            attempts.begin("ana").unwrap();
        }
        tokio::time::advance(BLOCK - Duration::from_secs(1)).await;
        assert!(attempts.begin("ana").is_err());
        attempts.begin("bia").expect("outro nome não é afetado");
        tokio::time::advance(Duration::from_secs(1)).await;
        attempts.begin("ana").expect("tentar durante o bloqueio não o prolonga");
        attempts.succeed("ana");
        for _ in 0..ATTEMPTS {
            attempts.begin("ana").expect("acertar zera a contagem");
        }
    }
}
