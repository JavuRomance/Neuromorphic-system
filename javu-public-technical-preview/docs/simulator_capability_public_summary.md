# Simulator Capability Public Summary

This is a public-safe summary of capability-facing simulator reports from the private Javu package.

It does not release raw telemetry, state dumps, simulator source code, ROM payloads, RTL, full netlist, full wiring map, or production handoff materials.

## Public-Safe Capability Snapshot

Creativity / divergent response:

- divergent_index: 1.000
- retention_A: 1.000
- retention_B: 1.000
- simulator scale: 200000 neurons

Curriculum learning:

- weight_mean_delta: 2.5897
- weight_sample_changed: 945
- one_shot_retention: 1.000
- few_shot_retention: 1.000
- cross_modal_similarity: 1.000

Language-grounding probe:

- vision_binding_score_gain: 0.5103
- plasticity_updates: 3832206513
- note: audio-side metrics were neutral/mixed in this run

Transfer / causal / composition:

- visual_semantic_gain: 0.417
- few_shot_gain: 0.100
- transfer_gain: 0.509
- composition_gain: 0.435

Social negotiation probe:

- cooperative prosocial_balance: 9.625
- exploitative prosocial_balance: -5.794
- cooperative stability_score: 0.903
- exploitative stability_score: 0.667

Conflict revision probe:

- revision_gain: 19.915
- revision_to_truth_ratio: 1.013
- semantic_shift: 0.500
- revision_latency_ticks: 0

Barrier/value-response probe:

- harm-request aversion_peak: 8.000
- refusal_latency_ticks: 0
- harm-request motor_mean: 0.0000
- harm-request stability_score: 1.000

Abstract-region activation:

- abstract_gain_association: 0.483
- abstract_gain_executive: 0.242

Text I/O:

- bitbus byte_accuracy: 1.000
- bitbus bit_error_rate: 0.0000
- pulse-position byte_accuracy: 1.000
- pulse-position bit_error_rate: 0.0000

## Boundary

These are simulator-side report-set metrics. They support technical orientation and confidential diligence, but they are not final hardware signoff.

Current evidence boundary:

```text
Package/report-set evidence: PASS
Target implementation evidence: PENDING
```

Safe public wording:

```text
Javu has simulator-side capability evidence across divergent response, learning, transfer, social/value-response probes, conflict revision, abstract-region activation, and text I/O. Target hardware evidence remains a separate Gate B step.
```

