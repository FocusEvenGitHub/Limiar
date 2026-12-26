# 0009 — Login do Limiar com senha própria

**Status: Aceito** (2026-12-26, na autonomia dada pelo Henry). **Precisa da decisão do Henry: exige uma dependência nova.**

| Opção | Ganha | Perde |
|---|---|---|
| A. Perfil sem senha | Sem dependência, entrada em um clique | Qualquer pessoa no PC usa qualquer conta; não demonstra autenticação |
| **B. Nome e senha, com Argon2id** | Separação real entre contas e valor de estudo | Dependência nova (`argon2`); senha esquecida não tem recuperação |

**Decisão proposta: B**, com estas regras:

- O banco guarda só o hash Argon2id com sal. A senha nunca vai para log, evento, `View` nem mensagem de erro.
- `Request` deriva `Debug`: a senha usa um tipo próprio cujo `Debug` não a mostra.
- O formulário pede nome e senha **do Limiar**, sem e-mail nem Riot ID, e avisa para não usar a senha da Riot.
- Sem "lembrar de mim": cada janela pede a senha ao abrir.

**Limite.** A senha separa contas dentro do app. Quem tem acesso aos arquivos do usuário do sistema lê o banco, que não é
criptografado.
