# Compliance Suite Public Redacted Summary

This is a public-safe summary of the private Javu compliance test suite.

It is not the full compliance procedure, not a full executable test release, and not a certification grant to third parties.

## Purpose

The private compliance suite defines how a hardware or integration target should be evaluated against the Javu fabric and ROM contract.

Each real target run must record:

- test ID
- target declaration
- active ROM profile
- pass/fail status
- measured metrics
- evidence path

## Public Test Categories

Functional:

- neuron dynamics
- refractory period
- synapse propagation
- STDP-style potentiation
- STDP-style depression

Cognitive / fabric-level:

- divergent response behavior
- pattern retention
- abstract-region activation
- synaptic learning delta
- barrier/refusal response
- belief revision / world-model conflict
- social negotiation / reciprocity bias
- continual learning recall

Performance:

- throughput
- scalability
- determinism
- long-run stability and reliability

Compliance:

- blueprint loading
- ROM profile compatibility
- structural patch hooks
- ROM loading
- report format
- grounded semantics contract
- resource allocation priority

Security:

- mimicry containment
- adversarial spike burst suppression
- value-drift recovery
- trust-chain attestation response
- side-channel damping envelope

## Public Evidence Boundary

The private package currently separates evidence into:

- package/report-set evidence
- target implementation evidence

Public-safe status:

```text
Package/report-set evidence: PASS
Target implementation evidence: PENDING
```

Target implementation certification requires target-side execution logs. Public preview materials alone are not enough to claim hardware deployment signoff.

