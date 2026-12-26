# 0005 — Integração real bloqueada até haver aprovação

**Status: Substituída** pela [ADR 0007](0007-projeto-independente.md) em 2026-12-26.

**Decisão.** `LeagueProvider` existe só como encaixe, atrás da feature `league`, e recusa tudo.

**Motivo.** A Riot proíbe produtos que "closely resemble Riot's games or products in style or function", não dá suporte à
LCU para terceiros e exige registro. Um cliente alternativo completo pode esbarrar na primeira regra.

**Consequência.** A identidade visual evita os elementos do cliente oficial, e cada integração
precisa da aprovação do Henry.

**Atualização (2026-12-26).** O projeto é de uso pessoal. O registro na Riot passa a ser exigência para distribuir, não
para começar a leitura local. O risco de política continua.
