// Public-safe excerpt. This shows state categories and field structure only.
// It is not a complete implementation and does not include private runtime code.

#[derive(Clone, Copy, Debug)]
pub enum FixedType {
    FxI8Q7 = 0,
    FxI16Q8 = 1,
    FxI32Q16 = 2,
    I16 = 3,
    I32 = 4,
}

pub struct FieldSpec {
    pub name: &'static str,
    pub offset_bytes: u16,
    pub size_bytes: u8,
    pub fixed_type: FixedType,
}

// Neuron state: membrane, adaptation, refractory state, firing EMA, last spike.
pub const NEURON_FIELDS_PUBLIC: &[FieldSpec] = &[
    FieldSpec { name: "v_mem", offset_bytes: 0, size_bytes: 2, fixed_type: FixedType::FxI16Q8 },
    FieldSpec { name: "adapt", offset_bytes: 2, size_bytes: 2, fixed_type: FixedType::FxI16Q8 },
    FieldSpec { name: "refrac", offset_bytes: 4, size_bytes: 2, fixed_type: FixedType::FxI16Q8 },
    FieldSpec { name: "rate_ema", offset_bytes: 6, size_bytes: 2, fixed_type: FixedType::FxI16Q8 },
    FieldSpec { name: "last_spike", offset_bytes: 8, size_bytes: 4, fixed_type: FixedType::I32 },
];

// Synapse state: weight, eligibility, pre/post traces, second-order traces, update tick.
pub const SYNAPSE_FIELDS_PUBLIC: &[FieldSpec] = &[
    FieldSpec { name: "weight", offset_bytes: 0, size_bytes: 2, fixed_type: FixedType::FxI16Q8 },
    FieldSpec { name: "elig", offset_bytes: 2, size_bytes: 2, fixed_type: FixedType::FxI16Q8 },
    FieldSpec { name: "pre_trace", offset_bytes: 4, size_bytes: 2, fixed_type: FixedType::FxI16Q8 },
    FieldSpec { name: "post_trace", offset_bytes: 6, size_bytes: 2, fixed_type: FixedType::FxI16Q8 },
    FieldSpec { name: "pre_trace2", offset_bytes: 8, size_bytes: 2, fixed_type: FixedType::FxI16Q8 },
    FieldSpec { name: "post_trace2", offset_bytes: 10, size_bytes: 2, fixed_type: FixedType::FxI16Q8 },
    FieldSpec { name: "last_update", offset_bytes: 12, size_bytes: 4, fixed_type: FixedType::I32 },
];

// Modulator state: acetylcholine, norepinephrine, dopamine, serotonin-like signal,
// adenosine-like pressure, and stress.
pub const MODULATOR_FIELDS_PUBLIC: &[FieldSpec] = &[
    FieldSpec { name: "ach", offset_bytes: 0, size_bytes: 2, fixed_type: FixedType::FxI16Q8 },
    FieldSpec { name: "ne", offset_bytes: 2, size_bytes: 2, fixed_type: FixedType::FxI16Q8 },
    FieldSpec { name: "da", offset_bytes: 4, size_bytes: 2, fixed_type: FixedType::FxI16Q8 },
    FieldSpec { name: "ht", offset_bytes: 6, size_bytes: 2, fixed_type: FixedType::FxI16Q8 },
    FieldSpec { name: "adeno", offset_bytes: 8, size_bytes: 2, fixed_type: FixedType::FxI16Q8 },
    FieldSpec { name: "stress", offset_bytes: 10, size_bytes: 2, fixed_type: FixedType::FxI16Q8 },
];

// Oscillator and structural state exist in the private package.
// Public field names: phase, sleep_pressure, offline_gate, amplitude, phase_drift,
// growth_budget, prune_pressure, novelty_charge, resource_state.

