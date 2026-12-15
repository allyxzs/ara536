# ARA 536 — Escrita Criativa

![Demonstração do Escrita Criativa](assets/demo.gif)

<img src="assets/logo.svg" width="96" align="left" alt="Logo do ARA 536">

**Histórias, personagens e revisão — na sua máquina, tecla a tecla.**

O Escrita Criativa é o agente de domínio de escrita da família ARA:
analisa o seu texto (contagens, legibilidade, diálogo, repetições,
personagens citados), sorteia prompts de cena por semente e monta o
esqueleto de 3 atos da sua premissa. Tudo local e privado, em Rust só com
a biblioteca padrão — nenhuma crate externa, nenhuma rede. E com
honestidade: **não é IA**. Legibilidade é a fórmula de Flesch adaptada ao
português com heurística de sílabas, personagens são palavras
capitalizadas contadas, e os prompts são combinações determinísticas de
listas locais. Quem escreve é você.

![Interface do Escrita Criativa](assets/print.png)

## O que ele faz

- **Análise de texto**: caracteres, palavras, frases, parágrafos, sílabas,
  palavras/frase, sílabas/palavra, índice de legibilidade e nível
  (muito fácil → muito difícil), tempo de leitura estimado (~200
  palavras/min).
- **Diálogo**: linhas começadas por travessão/aspas e o percentual delas.
- **Repetições**: palavras de conteúdo mais repetidas (sem stopwords) —
  para caçar o "pensou, pensou, pensou" da revisão.
- **Personagens citados**: nomes capitalizados fora do início de frase,
  com contagem de menções.
- **Prompts por semente**: mesma semente, mesmo prompt (personagem +
  cenário + conflito + objeto), para desafios diários reproduzíveis.
- **Estrutura em 3 atos**: esqueleto honesto a partir da sua premissa.

## Exemplos reais (demo offline, valores conferidos)

A demo analisa a cena de exemplo (`exemplo/historia.txt`, a Marina na
estação) e roda sem rede:

- **134 palavras · 10 frases · 2 parágrafos · 728 caracteres**
- Legibilidade **81,19 (muito fácil)** · 13,4 palavras/frase · 1,82
  sílabas/palavra
- Diálogo: **2 linhas (50%)** · leitura estimada **0,67 min**
- Repetidas: **marina ×5, trem ×4, pensou ×3, carta ×2, dono ×2**
- Personagens citados: **Marina ×3, Tomás ×2**
- Prompt da semente 13: *"Escreva uma cena em que uma violinista de rua,
  num farol durante a tempestade, ouve o próprio nome chamado de um lugar
  impossível. Objeto em cena: um relógio de bolso parado."*

![Gráfico das palavras repetidas](assets/grafico.svg)

## Como rodar

Só Rust (cargo) da biblioteca padrão — nenhuma dependência.

```bash
./bin/ara536 demo                                  # demonstração offline
./bin/ara536 analisar exemplo/historia.txt         # análise em JSON
./bin/ara536 prompt --semente 42                   # prompt reproduzível
./bin/ara536 estrutura "uma cartógrafa perde o mapa da própria cidade"
./bin/ara536 grafico assets/grafico.svg            # gráfico do próprio código
./bin/ara536 serve                                 # http://127.0.0.1:5360
```

## Interface web

Em `http://127.0.0.1:5360` (só localhost) fica a **máquina de escrever**:
folha no rolo onde você escreve a cena, fileiras de teclas redondas que
digitam na folha, barra de espaço, e os botões de analisar (resultado na
margem da folha) e sortear prompt por semente.

## API JSON

| Rota | O que faz |
|---|---|
| `GET /api/health` | saúde do agente |
| `GET /api/demo` | análise da cena de exemplo |
| `GET /api/prompt?semente=13` | prompt determinístico da semente |
| `POST /api/analisar` | `{"texto": "..."}` → análise completa |

## Testes

```bash
make test    # cargo test: núcleo, demo, gráfico e servidor
make check   # testes + gráfico byte a byte
```

## Privacidade

Local e privado por desenho: servidor só em `127.0.0.1:5360`, sem rede
externa, sem CDN, sem telemetria. Seu manuscrito não sai da máquina.

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
