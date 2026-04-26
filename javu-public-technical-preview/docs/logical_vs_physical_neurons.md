# Logical vs Physical Neurons

The public count `238404267875 logical neurons` means Javu has a very large logical fabric.

It does not mean every logical neuron must be instantiated as a dedicated physical neuron on one small chip.

## Logical Fabric

Logical neurons are architectural elements in the fabric definition. They describe scale, topology, regions, populations, and behavioral organization.

The logical fabric can be used to drive several physical strategies:

- direct physical mapping
- multiplexed physical substrate
- region-active execution
- chiplet architecture
- board-level neuromorphic brain module
- multi-chip substrate
- larger rack/lab-scale substrate

## Physical Realization

Physical realization depends on:

- process node
- standard-cell library
- SRAM/ROM macro strategy
- IO/padframe
- power target
- latency target
- throughput target
- multiplex factor
- deployment form factor

For humanoid robotics, the realistic public frame is:

```text
Javu can be treated as a large logical cognitive fabric mapped onto a scalable physical substrate, where active regions and state are scheduled according to power and deployment constraints.
```

For large-scale lab/server deployment, more of the logical fabric can be mapped using multi-chip or larger-module realization.

## Why This Matters

This distinction prevents overclaiming and keeps the technical position strong. The large logical count is meaningful as architecture scale, but physical performance must be declared by the target implementation operator.

