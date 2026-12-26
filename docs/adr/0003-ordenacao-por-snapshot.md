# 0003 — Snapshot em vez de reordenar eventos

**Decisão.** Diante de lacuna ou transição impossível, o app descarta o evento e pede o estado completo.

**Alternativa rejeitada.** Guardar e reordenar eventos: exige prazo de espera e ainda precisa de snapshot quando um se perde.

**Consequência.** Todo provider precisa oferecer um snapshot coerente com `epoch` e `seq`.
