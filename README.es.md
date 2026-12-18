# Robot Rights Debate Lab · ara2067

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Pon los argumentos en atriles y pésalos abiertamente.

Debate estructurado sobre estatus y responsabilidad de robots: pesa la evidencia de estatus moral frente al caso de la responsabilidad humana.

## Qué hace

A local-first Rust agent (standard library only, zero dependencies) with a dark premium dashboard — debate podium scales, accent `#38bdf8` — in English, Portuguese and Spanish. It scores six dimensions (0–5, weighted; the risk dimension is inverted) into a 0–100 index with a band, strongest drivers and next actions:

- **Evidencia de sintiencia** (1/5 in the demo)
- **Autonomía y agencia** (3/5 in the demo)
- **Rol social y vínculos** (4/5 in the demo)
- **Vulnerabilidad al daño** (2/5 in the demo)
- **Control humano retenido** (4/5 in the demo, riesgo)
- **Precedente jurídico** (1/5 in the demo)

## Demo determinista

```text
ara2067 Robot Rights Debate Lab — demo (fictional, 2026-12-18)
- Sentience evidence: 1/5
- Autonomy and agency: 3/5
- Social role and bonds: 4/5
- Vulnerability to harm: 2/5
- Human control retained: 4/5 (risk)
- Legal precedent: 1/5
Index: 37.1/100 — Responsibility case dominates
Next actions:
- Strengthen sentience evidence before relying on this scenario.
- Reduce human control retained with explicit safeguards and review.
- Strengthen legal precedent before relying on this scenario.
Note: Philosophy lab, not law. Scores structure a debate; they grant no rights and settle no liability — courts and legislatures do that.
```

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```sh
./bin/ara2067 demo
./bin/ara2067 assess exemplo/cenario.json
./bin/ara2067 grafico assets/grafico.svg   # TypeScript agents print the SVG to stdout
./bin/ara2067 serve   # http://127.0.0.1:20670
./bin/ara2067 --version
make check
```

## API

- `GET /api/health` → `{"ok":true,"agente":"ara2067","porta":20670}`
- `GET /api/demo` → deterministic demo result as JSON
- `POST /api/assess` with `{"values":{...0-5 per dimension...}}` → score, band, drivers, recommendation codes

## Pruebas

`make check` runs the test suite (including trilingual UI/README checks), verifies `assets/grafico.svg` byte-for-byte against the `grafico` command, and runs the demo and the example assessment.

## Privacidad

Binds only to `127.0.0.1:20670`. No external network, no CDN, no telemetry, no accounts. Your inputs never leave this machine.

## Límites honestos

Laboratorio de filosofía, no de derecho. Las puntuaciones estructuran un debate; no conceden derechos ni definen responsabilidad: eso lo hacen tribunales y legisladores. The index is a transparent weighted average of your own 0–5 judgements — garbage in, garbage out. Demo data is fictional and fixed (2026-12-18).

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
