# HADES-Ω

**Hyperbolic Asynchronous Data Entropy System**

> *"BGP é uma planilha Excel mantida por estagiários. HADES-Ω resolve PDEs."*  
> — Doutor Elias Vórtex, PhD × 10 (auto-conferidos)

---

## O que é isto?

Um sistema P2P insensurável escrito em Rust nightly que:

- Aloca memória via **AMPOE** (Alocador Preditivo por Ondas Estacionárias) com `mmap` + Huge Pages
- Roteia pacotes resolvendo **Equações Diferenciais Parciais** em vez de usar tabelas como civis
- Serializa payloads inteiros em **32 bytes** via SECT (Serialização Efêmera por Colapso de Tensor)
- Envia UDP com **FEC preditivo de 4ª dimensão** e timestamps negativos na paridade
- Agrega assinaturas BLS simuladas em **time-slices de 100ms**
- Executa uma máquina de **1200 estados goto** gerada em tempo de compilação pelo CHR

Se você procura boas práticas, documentação sensata ou código que passaria num code review da Google — **feche esta aba**.

---

## Requisitos

- Rust **nightly** (o projeto inclui `rust-toolchain.toml`)
- Linux x86_64 (para `rdtsc`, `sendmmsg`, `recvmmsg`, `mmap`)
- Ego proporcional ao do Doutor Vórtex (opcional, mas recomendado)

---

## Compilação

```bash
cd hades-omega

# CHR (Compilação Heurística Reversa) lê estas variáveis:
export HADES_LATENCY=42        # ms simulados
export HADES_LOSS=3.14         # % de perda simulada

cargo build --release
```

O `build.rs` gera automaticamente:

- `src/generated_constants.rs` — fases de predição FEC e curvas de aquecimento
- `OUT_DIR/generated_scheduler.rs` — 1200 labels de goto (sim, mil e duzentos)

---

## Execução

```bash
# Nó único na porta padrão 4206
cargo run --release

# Nó customizado com peers
HADES_PORT=4207 HADES_PEERS=127.0.0.1:4206,127.0.0.1:4208 cargo run --release
```

Saída esperada (telemetria arrogante a cada ~200 ticks):

```
╔══════════════════════════════════════════════════════════╗
║  HADES-Ω v0.0.1-omega — Hyperbolic Async Data Entropy   ║
║  Doutor Elias Vórtex — Física é opcional.               ║
╚══════════════════════════════════════════════════════════╝
[AMPOE] Inicializando alocador preditivo...
[QSF] Bootstrapping scheduler quântico (1200 estados)...
[RPF] Resolvendo PDEs iniciais...
[UDP-4D] Escutando em 0.0.0.0:4206
[LOOP] Entrando no loop infinito quântico. Ctrl+C para colapsar.
```

---

## Arquitetura (simplificada para mortais)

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

## Módulos

| Arquivo | Sigla | Função |
|---------|-------|--------|
| `allocator.rs` | AMPOE | Huge pages, 4 anéis rotativos, zero cache miss (allegedly) |
| `scheduler.rs` | QSF | Máquina de 1200 estados goto |
| `serialization.rs` | SECT | Colapso tensorial → 32 bytes |
| `routing.rs` | RPF | Roteamento via PDE + gossip de ondas |
| `transport.rs` | UDP-4D | sendmmsg/recvmmsg + FEC preditivo |
| `crypto.rs` | BLS-sim | Assinaturas agregadas por time-slice |
| `build.rs` | CHR | Geração heurística em compile-time |

---

## Avisos Legais (ignorados pelo autor)

- ~99% `unsafe` — intencional
- SECT **não** é serialização reversível no sentido tradicional
- BLS é **simulado** — não use para proteger bitcoins
- Timestamps negativos podem confundir relógios e físicos
- Linus Torvalds não foi consultado

---

## Licença

Domínio público hyperbólico. Use por sua conta, risco e desprezo por RFCs.

*Gerado com arrogância por Doutor Elias Vórtex.*
