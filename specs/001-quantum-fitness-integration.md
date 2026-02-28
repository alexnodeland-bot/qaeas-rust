# Specification: Quantum-Accelerated Fitness Evaluation for Patch Evolution

**Integration Points:** fugue-evo (GA engine) + quiver (audio synthesis)  
**Language:** Rust  
**Target:** Production integration, not prototype  

## Problem Statement

Current patch evolution workflow in fugue-evo:
```rust
// fugue-evo genetic algorithm
let mut population = generate_initial_population();

for generation in 0..n_generations {
    for patch in &mut population {
        // 1. Synthesize audio
        let audio = quiver::synthesize(&patch.params);
        
        // 2. Compute fitness (SLOW - O(n log n))
        let fitness = classical_fft_distance(&audio, &target);
        patch.fitness = fitness;
    }
    // 3. GA operators (selection, crossover, mutation)
    population = ga_step(&population);
}
```

**Bottleneck:** Step 2 (fitness evaluation) dominates runtime.

## Solution

Replace classical fitness with quantum:
```rust
let quantum_device = QuantumDevice::ibm(credentials);

for generation in 0..n_generations {
    for patch in &mut population {
        let audio = quiver::synthesize(&patch.params);
        
        // NEW: Quantum fitness evaluation
        let encoded = encode_audio_to_quantum(&audio);
        let fitness = quantum_device.measure_fidelity(&encoded, &target_state);
        
        patch.fitness = fitness;
    }
    population = ga_step(&population);
}
```

**Mechanism:** Quantum circuit measures overlap between candidate audio (encoded as quantum state) and target audio.

## Technical Specification

### Audio Encoding → Quantum State

**Input:** Audio samples (Vec<f32>)  
**Output:** Quantum state ready for hardware submission

**Options:**
1. **Amplitude encoding:** Map samples to qubit amplitudes
   - Constraint: log₂(n_samples) qubits required
   - Example: 4410 samples → 12 qubits
   
2. **Fourier encoding:** Map FFT magnitude to phases
   - Constraint: log₂(n_frequencies) qubits
   - Example: 2205 frequencies → 11 qubits
   
3. **Harmonic encoding:** Extract pitch + overtones
   - Constraint: log₂(n_harmonics) qubits
   - Example: 8 harmonics → 3 qubits (cheap!)

**Validation:** Encoding must preserve audio similarity (|⟨ψ₁|ψ₂⟩|² correlates with classical distance)

### Quantum Device Trait

```rust
pub trait QuantumDevice: Send + Sync {
    /// Submit circuit, get measurement result
    fn measure_fidelity(
        &self,
        candidate_state: &QuantumState,
        target_state: &QuantumState,
        n_shots: usize,  // measurement repetitions
    ) -> Result<f32, QuantumError>;  // fitness 0-1
    
    /// Check device status (qubits available, queue depth, etc.)
    fn status(&self) -> Result<DeviceStatus, QuantumError>;
    
    /// Get error rates for this device
    fn error_model(&self) -> &ErrorModel;
}

pub struct QuantumState {
    n_qubits: usize,
    amplitudes: Vec<Complex<f32>>,  // or circuit description
}
```

**Implementations:**
- `IBMQuantumDevice` - IBM Qiskit REST API
- `IonQDevice` - IonQ REST API  
- `LocalSimulator` - Rust-based simulator (qiskit-lite or custom)

### Fitness Measurement Circuit

**Swap test** (primary):
```
Circuit: 2n+1 qubits
  - Qubits [0:n]: |ψ_candidate⟩
  - Qubits [n:2n]: |ψ_target⟩
  - Qubit 2n: ancilla
  
Gates: ~30 (NISQ-viable)
  
Measurement: P(ancilla = 0) = (1 + |⟨ψ₁|ψ₂⟩|²) / 2
Fidelity = 2*P(0) - 1
```

**Depth constraint:** Must be < 100 gates (current NISQ hardware limit)

**Error impact:** Each gate adds ~0.1-1% error
- Depth 30 → ~3% total error
- Realistic fidelity degradation: ~10-15% from ideal

### Integration with fugue-evo

**Fitness function trait in fugue-evo:**
```rust
pub trait Fitness: Send + Sync {
    fn evaluate(&self, genome: &Trace) -> f64;
}

// Our implementation
pub struct QuantumFitness {
    device: Box<dyn QuantumDevice>,
    encoder: AudioEncoder,
    target_state: QuantumState,
}

impl Fitness for QuantumFitness {
    fn evaluate(&self, genome: &Trace) -> f64 {
        // 1. Extract patch parameters from genome
        let params = extract_patch_params(genome);
        
        // 2. Synthesize audio via quiver
        let audio = quiver::synthesize(&params);
        
        // 3. Encode to quantum state
        let encoded = self.encoder.encode(&audio);
        
        // 4. Measure fidelity on quantum hardware
        self.device.measure_fidelity(&encoded, &self.target_state, 512)
            .unwrap_or(0.0)  // fallback if quantum fails
    }
}
```

### Integration with quiver

**Quiver patch → GA genome:**
```rust
// Quiver patch (simplified)
pub struct SynthPatch {
    pub vco_freq: f32,      // 0-1 normalized
    pub vcf_cutoff: f32,
    pub vca_level: f32,
    pub lfo_freq: f32,
}

// Convert to/from fugue-evo Trace
impl From<&SynthPatch> for Trace {
    fn from(patch: &SynthPatch) -> Self {
        // Map patch params to genome choices
    }
}

// Synthesize from genome
pub fn patch_from_genome(genome: &Trace) -> SynthPatch {
    // Map genome choices back to patch params
}
```

**Rendering pipeline:**
```rust
let patch = patch_from_genome(&genome);
let audio = quiver::synthesize(
    &patch,
    sample_rate: 44100,
    duration: 0.1,  // 100ms
);
```

## Acceptance Criteria

### Functional
- [ ] Audio encoding produces valid quantum states (normalized, proper dimensions)
- [ ] QuantumDevice trait compiles with real hardware implementations
- [ ] Swap test circuit has depth < 100 gates
- [ ] Fitness measurement works with real quantum hardware (IBM or IonQ)
- [ ] Fallback to classical works if quantum unavailable
- [ ] Results reproducible (with same PRNG seed)

### Integration
- [ ] Drop-in replacement for classical fitness in fugue-evo
- [ ] Seamless quiver patch synthesis
- [ ] Full end-to-end: GA evolves quiver patches via quantum fitness

### Performance
- [ ] Speedup ≥ 20% vs classical baseline (realistic goal, not 46% synthetic)
- [ ] Circuit overhead < 50% of total runtime
- [ ] Error accumulation < 10% fidelity degradation

### Quality
- [ ] Compiles with zero warnings
- [ ] No unsafe code (or justified with comments)
- [ ] Error handling for all quantum operations
- [ ] Hardware errors documented (error rates, fallback behavior)

## Open Questions

1. **Which quantum hardware?** IBM (free tier), IonQ (more expensive), local simulator?
2. **Error rates?** Real measurements needed, not assumptions
3. **Speedup threshold?** At what population size does quantum help?
4. **Scaling?** How many patches can we evaluate per generation?
5. **Fallback behavior?** Classical evaluation as backup when quantum fails?

## Non-Goals

- Full quantum error correction (NISQ constraints)
- Multi-objective fitness (future)
- Real-time patch evolution (batch processing first)
- Integration with other synthesis platforms (quiver only)

## Timeline

- Week 1: Architecture + trait design
- Week 2-3: Hardware clients (IBM, IonQ APIs)
- Week 3: Audio encoding + validation
- Week 4: fugue-evo + quiver integration
- Week 5: Real hardware testing + benchmarking
- Week 6: Documentation + publication readiness

**Total:** 6 weeks to production-ready integration
