# Hardware Specification Public Redacted Summary

This is a public-safe summary of the private Javu hardware specification.

It is not a foundry package, not a GDSII/OASIS release, not a PDK-bound hard macro, and not a tapeout claim.

## Current Public Hardware Position

Javu is a neuromorphic semiconductor technology base with implementation-facing collateral in the private package.

The private hardware contract is aligned to:

- logical fabric netlist
- ROM profile contract
- Q8.8 fixed-point semantics
- event-driven spike execution
- per-synapse weight and delay semantics
- local plasticity program selection
- deterministic replay expectations
- generated semiconductor collateral
- generic synthesis/floorplanning hooks
- DFT/scan/MBIST-oriented wrapper hooks

## Public Structural Envelope

- Regions: 24
- Populations: 174
- Projections: 3317
- Logical neurons: 238404267875
- ROM tables: 17
- ROM size: 4992 bytes per profile
- Numeric format: signed Q8.8 fixed-point

## Logical vs Physical Boundary

The `238404267875` count is a logical fabric count. It must not be presented as a guaranteed one-chip physical neuron count.

Physical realization depends on:

- mapping mode
- multiplex factor
- target node
- standard-cell library
- SRAM/ROM macro strategy
- IO/padframe
- clocking
- power envelope
- target latency and throughput envelope
- backend signoff results

## What Exists In The Private Package

Public-safe description:

- logical fabric contract
- ROM semantics and descriptors
- generated RTL/collateral for compute, routing, control, scan, and MBIST-oriented integration shells
- deterministic memory images
- generic SDC/MMMC/Yosys/OpenROAD-style hooks
- physical partition scaffold
- verification, smoke, scaling, and simulator-side evidence

## What Does Not Exist In This Public Preview

This public preview does not include:

- full RTL package
- full memory images
- full source-of-truth netlist
- full wiring map
- full ROM payloads
- foundry PDK binding
- standard-cell library binding
- SRAM/ROM hard macro binding
- IO ring or padframe
- UPF/CPF package
- CTS/routed database
- extracted parasitics
- final STA/IR/EM/DRC/LVS signoff
- GDSII/OASIS database

## Correct Public Claim

Use:

```text
Javu has a foundry-neutral, implementation-facing semiconductor collateral package suitable for confidential due diligence and operator/foundry-path evaluation.
```

Do not use:

```text
Javu is already a final foundry-signed-off chip.
```

