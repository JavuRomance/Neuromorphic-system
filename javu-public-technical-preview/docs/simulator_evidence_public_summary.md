# Simulator Evidence Public Summary

This is a public-safe summary of simulator-side evidence from the private Javu package.

It is not a release of raw telemetry, state dumps, simulator source code, RTL, ROM payloads, or production handoff artifacts.

## Evidence Scope

The private package contains simulator/report-set evidence for:

- ROM inspection
- ROM robustness
- long-run stability
- learning-profile long-run behavior
- package preflight
- semiconductor collateral audit
- Gate A / Gate B evidence separation

## Public-Safe Results

Long-run stability profile:

- mode: simulator
- duration: 100000 ticks
- drift_score: 0.0436
- saturation_ratio: 0.000000
- uptime_ticks: 100000
- throughput_ticks_per_sec: 153.77

Long-run learning profile:

- mode: simulator
- ROM profile: learning
- duration: 100000 ticks
- drift_score: 0.0435
- saturation_ratio: 0.000026
- uptime_ticks: 100000
- throughput_ticks_per_sec: 140.39

ROM robustness:

- projections parsed: 3317
- worst drift_score: 0.043600
- worst saturation_ratio: 0.000026
- minimum uptime_ticks observed: 100000
- robustness score: 79.4 / 100
- verdict: PASS

Package preflight:

- steps: 20
- failed: 0
- status: PASS

Semiconductor collateral audit:

- checks: 102
- failed: 0
- status: PASS

## Gate Boundary

The package report-set is suitable for public technical orientation and confidential due diligence.

Target implementation evidence is intentionally separated:

- Gate A: package/report-set evidence
- Gate B: target implementation evidence

Current public-safe status:

```text
Gate A: PASS
Gate B: PENDING
```

Gate B requires target-side logs from a hardware, hardware-in-loop, emulation, MPW, or operator-backed implementation path. This public preview does not claim final target signoff.

