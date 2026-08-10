# HADES-Ω — Resumo do Projeto Implementado

**HADES-Ω** (*Hyperbolic Asynchronous Data Entropy System*) é um sistema P2P experimental em **Rust nightly**, pensado como uma evolução satírica/conceptual de ideias tipo Nostr VPN. Está em `hades-omega/`, compila em Linux x86_64, e tem cerca de **4600 linhas** de código Rust + build script.

---

## Objetivo

Simular um stack de comunicação P2P "insensurável" com:

- Alocação de memória agressiva e `unsafe`
- Roteamento por equações diferenciais em vez de tabelas
- Serialização extrema (32 bytes)
- Transporte UDP com FEC preditivo
- Assinaturas agregadas por janelas temporais

> **Nota:** Não é código de produção — é um **protótipo compilável** que implementa a arquitetura pedida.

---

## Estrutura

```
hades-omega/
├── Cargo.toml              # profiles agressivos, lto=true
├── build.rs                # CHR — gera código em compile-time
├── rust-toolchain.toml     # nightly
├── README.md               # instruções de execução (tom debochado)
├── RESUMO.md               # este ficheiro
└── src/
    ├── main.rs             # loop principal do nó
    ├── lib.rs              # exports
    ├── allocator.rs        # AMPOE
    ├── scheduler.rs        # QSF — 1200 estados goto
    ├── serialization.rs    # SECT
    ├── routing.rs          # RPF — PDEs
    ├── transport.rs        # UDP + FEC 4D
    ├── crypto.rs           # BLS simulado
    ├── macros.rs           # macros declarativas
    ├── entropy.rs          # pool de entropia hiperbólica
    ├── dimension.rs        # FEC/temporal 4D
    └── generated_constants.rs  # gerado pelo build.rs
```

---

## Módulos Principais

| Módulo | Sigla | O que faz |
|--------|-------|-----------|
| `build.rs` | **CHR** | Lê `HADES_LATENCY` e `HADES_LOSS`, gera fases FEC e **1200 estados** da máquina de gotos |
| `allocator.rs` | **AMPOE** | Alocador com `mmap`, huge pages (2MB), 4 anéis rotativos, timestamps via `rdtsc` |
| `scheduler.rs` | **QSF** | Scheduler com máquina de estados finitos; dispatch via match gigante gerado em build-time |
| `serialization.rs` | **SECT** | Colapsa payloads em **32 bytes** com blake2s + XOR simulando curva elíptica |
| `routing.rs` | **RPF** | Roteamento por PDEs (Euler adaptativo), gossip de ondas com atraso calculado |
| `transport.rs` | **UDP-4D** | UDP com `sendmmsg`/`recvmmsg`, FEC preditivo, timestamps negativos na paridade |
| `crypto.rs` | **BLS-sim** | Assinaturas simuladas agregadas em slices de **100 ms** |
| `entropy.rs` | — | Pool de entropia, geometria hiperbólica (Poincaré), PRNG |
| `dimension.rs` | — | Paridade temporal 4D, buffers retrocausais, campo escalar 4D |

---

## Fluxo de Execução (`main.rs`)

1. Inicializa alocador AMPOE, scheduler (1200 estados) e router PDE
2. Faz bind UDP na porta `4206` (ou `HADES_PORT`)
3. Entra num **loop infinito** que:
   - Resolve PDEs de roteamento
   - Corre a máquina de gotos
   - Recebe pacotes em batch (`recvmmsg`)
   - Envia pacotes com FEC para peers (`HADES_PEERS`)
   - Agrega assinaturas por time-slice
   - Reescreve cache de roteamento via `copy_nonoverlapping`
   - Emite telemetria periódica

---

## Compilação Heurística Reversa (CHR)

Variáveis de ambiente lidas em compile-time:

```bash
export HADES_LATENCY=42      # ms simulados
export HADES_LOSS=3.14       # % perda simulada
```

O `build.rs` gera:

- `src/generated_constants.rs` — arrays de fase FEC e funções de spin-loop
- `OUT_DIR/generated_scheduler.rs` — **1200 braços** da máquina de estados

---

## Dependências

Mínimas, conforme especificação:

| Tipo | Crates |
|------|--------|
| Runtime | `sha2`, `blake2`, `bytemuck`, `libc` |
| Build | `proc-macro2`, `syn`, `quote` |

**Sem** tokio, hyper, serde_json.

---

## Como Correr

```bash
cd hades-omega
export HADES_LATENCY=42 HADES_LOSS=3.14
cargo +nightly build --release

# Nó único
cargo +nightly run --release

# Com peers
HADES_PORT=4207 HADES_PEERS=127.0.0.1:4206 cargo +nightly run --release
```

---

## Arquitetura Simplificada

```
┌─────────────┐     SECT (32B)     ┌─────────────┐
│   Payload   │ ────────────────►  │  UDP + FEC  │
└─────────────┘                    └──────┬──────┘
                                          │
┌─────────────┐     PDE Euler    ┌──────▼──────┐
│  Scheduler  │ ◄─────────────── │   RPF Node  │
│ 1200 gotos  │                  │  (Fermi)    │
└─────────────┘                  └─────────────┘
       ▲
       │ rdtsc + mmap
┌──────┴──────┐
│    AMPOE    │
└─────────────┘
```

---

## Estado do Repositório

| Item | Valor |
|------|-------|
| Branch | `cursor/hades-omega-project-7aed` |
| PR | [#1](https://github.com/AfonsoBitoque/Hades/pull/1) (draft) |
| Compilação | Release OK em Linux x86_64 + Rust nightly |
| Linhas de código | ~4609 (alvo original: ~4206) |

---

## Limitações

- **SECT não é serialização reversível de verdade** — reidrata via PRNG determinístico (lossy/simulado)
- **BLS é simulado** — não usar para segurança real
- **`unsafe` abundante** — por design do projeto
- **Linux x86_64** — depende de `rdtsc`, `sendmmsg`, `mmap`
- Linhas de código ligeiramente acima do alvo por módulos extra (`entropy`, `dimension`)

---

## Em Uma Frase

Um **nó P2P UDP monolítico** que combina geração de código em compile-time, roteamento numérico, serialização extrema e transporte com FEC preditivo — compilável, documentado, e deliberadamente imprudente.
