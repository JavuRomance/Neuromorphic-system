# Neuromorphic Fabric Explainer

Javu is best explained as a structured neuromorphic fabric.

It is not a normal tensor engine where the main story is matrix multiplication. The fabric is organized around neural-style state, event-driven projection structure, modulation, oscillation, plasticity, and region-level organization.

## Fabric Layers

1. Region layer

The architecture contains named regions such as sensory, predictive, error, association, workspace, value, motor, homeostasis, sleep, memory, executive, metacognition, imagination, procedural memory, social cognition, causal inference, thalamic relay, cerebellum-forward, and structural allocator.

2. Population layer

Populations have roles such as:

- E: excitatory
- I: inhibitory
- M: modulator
- O: oscillator
- Motor: motor/output-facing population
- Barrier: constraint/safety-facing population

3. Projection layer

Projection entries bind pre-population to post-population through:

- profile
- weight table reference
- delay table reference
- plasticity program
- locked flag

4. ROM-governed behavior

ROM tables define deterministic fixed-point parameters for neuron behavior, synaptic behavior, delays, plasticity, eligibility, three-factor learning, homeostasis, metaplasticity, oscillation, value, growth, sleep, constraints, problem-solving, and region circuits.

5. Runtime state layout

State exists for:

- neuron state
- synapse state
- modulator state
- oscillator state
- structural state
- security state

## Why It Looks Biological

The biological inspiration is structural and functional:

- separate excitatory/inhibitory roles
- modulatory channels
- oscillatory state
- plasticity programs
- eligibility traces
- homeostatic and metaplastic control
- sleep/offline pressure and gating
- motor and barrier populations
- region-level organization

The correct claim is not that Javu is literally biological. The correct claim is that Javu is a biologically inspired neuromorphic semiconductor fabric.

