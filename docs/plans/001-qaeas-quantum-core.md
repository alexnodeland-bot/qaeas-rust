# Plan: QAEAS Quantum Core Implementation (Rust)

**Phase:** Build  
**Duration:** 4-6 weeks  
**Approach:** Test-driven, real hardware integration  

---

## Module Breakdown

### 1. `src/quantum/device.rs` — Abstract Quantum Interface

```rust
use std::error::Error;

#[derive(Clone)]
pub struct QuantumState {
    /// Number of qubits
    pub n_qubits: usize,
    /// Circuit description (not explicit amplitudes in simulation)
    /// For real hardware: circuit ID
    pub circuit_id: String,
}

#[derive(Debug)]
pub struct DeviceStatus {
    pub n_qubits: usize,
    pub queue_depth: usize,  // How many jobs ahead?
    pub is_available: bool,
}

#[derive(Debug)]
pub struct ErrorModel {
    pub single_qubit_error: f32,   // per gate
    pub two_qubit_error: f32,
    pub measurement_error: f32,
}

#[derive(Debug)]
pub enum QuantumError {
    APIError(String),
    CircuitError(String),
    HardwareUnavailable,
    Timeout,
}

pub trait QuantumDevice: Send + Sync {
    /// Measure fidelity |⟨ψ_candidate|ψ_target⟩|²
    /// 
    /// Returns: fitness value 0-1
    /// 
    /// # Errors
    /// - APIError: Network/API failure
    /// - HardwareUnavailable: Device offline
    /// - Timeout: Job took too long
    fn measure_fidelity(
        &self,
        candidate: &QuantumState,
        target: &QuantumState,
        n_shots: usize,
    ) -> Result<f32, QuantumError>;
    
    fn status(&self) -> Result<DeviceStatus, QuantumError>;
    fn error_model(&self) -> &ErrorModel;
}
```

**Tests:**
```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    /// Mock device for testing
    struct MockDevice;
    
    impl QuantumDevice for MockDevice {
        fn measure_fidelity(&self, ...) -> Result<f32, QuantumError> {
            // Return hardcoded fidelity for testing
            Ok(0.85)
        }
        // ...
    }
    
    #[test]
    fn test_identical_states_fidelity_1() {
        let device = MockDevice;
        let state = QuantumState { n_qubits: 8, circuit_id: "test".into() };
        
        let fidelity = device.measure_fidelity(&state, &state, 512).unwrap();
        assert!(0.95 < fidelity && fidelity <= 1.0);  // Allow shot noise
    }
    
    #[test]
    fn test_orthogonal_states_fidelity_05() {
        let device = MockDevice;
        let state1 = QuantumState { n_qubits: 8, circuit_id: "s1".into() };
        let state2 = QuantumState { n_qubits: 8, circuit_id: "s2".into() };
        
        // State2 is orthogonal to state1
        let fidelity = device.measure_fidelity(&state1, &state2, 512).unwrap();
        assert!(0.45 < fidelity && fidelity < 0.55);  // ~0.5
    }
}
```

---

### 2. `src/encoding/audio.rs` — Audio → Quantum State

```rust
pub struct AudioEncoder {
    encoding_type: EncodingType,
}

pub enum EncodingType {
    Amplitude,   // log₂(n_samples) qubits
    Fourier,     // log₂(n_frequencies) qubits
    Harmonic,    // log₂(n_harmonics) qubits (cheapest)
}

impl AudioEncoder {
    pub fn new(encoding_type: EncodingType) -> Self {
        Self { encoding_type }
    }
    
    /// Encode audio samples to quantum state
    /// 
    /// # Arguments
    /// * `audio`: Audio samples (f32)
    /// 
    /// # Returns
    /// QuantumState ready for circuit submission
    /// 
    /// # Errors
    /// * EncodingError: If audio violates constraints
    pub fn encode(&self, audio: &[f32]) -> Result<QuantumState, EncodingError> {
        match self.encoding_type {
            EncodingType::Amplitude => self.amplitude_encode(audio),
            EncodingType::Fourier => self.fourier_encode(audio),
            EncodingType::Harmonic => self.harmonic_encode(audio),
        }
    }
    
    fn amplitude_encode(&self, audio: &[f32]) -> Result<QuantumState, EncodingError> {
        // Normalize samples: sum(|a|²) = 1
        let norm = audio.iter().map(|a| a * a).sum::<f32>().sqrt();
        if norm == 0.0 {
            return Err(EncodingError::ZeroAudio);
        }
        
        let normalized: Vec<f32> = audio.iter().map(|a| a / norm).collect();
        let n_qubits = (audio.len() as f32).log2().ceil() as usize;
        
        Ok(QuantumState {
            n_qubits,
            circuit_id: format!("amplitude_{:x}", hash(&normalized)),
        })
    }
    
    fn fourier_encode(&self, audio: &[f32]) -> Result<QuantumState, EncodingError> {
        // FFT → magnitude normalization
        // n_qubits = log₂(n_frequencies)
        let n_qubits = (audio.len() as f32 / 2.0).log2().ceil() as usize;
        
        Ok(QuantumState {
            n_qubits,
            circuit_id: format!("fourier_{:x}", hash(audio)),
        })
    }
    
    fn harmonic_encode(&self, audio: &[f32]) -> Result<QuantumState, EncodingError> {
        // Peak detection → harmonic extraction
        // n_qubits = log₂(n_harmonics) ≈ 3-4
        let n_harmonics = detect_harmonics(audio);
        let n_qubits = (n_harmonics as f32).log2().ceil() as usize;
        
        Ok(QuantumState {
            n_qubits,
            circuit_id: format!("harmonic_{:x}", hash(audio)),
        })
    }
}
```

**Tests:**
```rust
#[test]
fn test_amplitude_encode_normalization() {
    let encoder = AudioEncoder::new(EncodingType::Amplitude);
    let audio = vec![3.0, 4.0];  // ||(3,4)|| = 5
    
    let state = encoder.encode(&audio).unwrap();
    assert_eq!(state.n_qubits, 1);  // log₂(2) = 1
}

#[test]
fn test_encode_zero_audio_fails() {
    let encoder = AudioEncoder::new(EncodingType::Amplitude);
    let audio = vec![0.0; 1024];
    
    let result = encoder.encode(&audio);
    assert!(matches!(result, Err(EncodingError::ZeroAudio)));
}

#[test]
fn test_encoding_determinism() {
    let encoder = AudioEncoder::new(EncodingType::Amplitude);
    let audio = vec![0.1, 0.2, 0.3];
    
    let state1 = encoder.encode(&audio).unwrap();
    let state2 = encoder.encode(&audio).unwrap();
    
    assert_eq!(state1.circuit_id, state2.circuit_id);  // Deterministic
}
```

---

### 3. `src/hardware/ibm.rs` — IBM Qiskit Backend

```rust
pub struct IBMDevice {
    api_key: String,
    hub: String,
    group: String,
    project: String,
    client: reqwest::Client,
}

impl IBMDevice {
    pub async fn new(
        api_key: String,
        hub: String,
        group: String,
        project: String,
    ) -> Result<Self, QuantumError> {
        // Validate credentials
        let client = reqwest::Client::new();
        
        Ok(Self {
            api_key,
            hub,
            group,
            project,
            client,
        })
    }
    
    async fn submit_swap_test(
        &self,
        candidate: &QuantumState,
        target: &QuantumState,
    ) -> Result<String, QuantumError> {
        // Build swap test circuit (30 gates, 17 qubits for 8-qubit states)
        let circuit = self.build_swap_test_circuit(candidate, target)?;
        
        // POST to IBM API
        let response = self.client
            .post("https://api.quantum-computing.ibm.com/v1/jobs")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&circuit)
            .send()
            .await
            .map_err(|e| QuantumError::APIError(e.to_string()))?;
        
        let job_id: String = response.json().await
            .map_err(|e| QuantumError::APIError(e.to_string()))?;
        
        Ok(job_id)
    }
    
    fn build_swap_test_circuit(
        &self,
        candidate: &QuantumState,
        target: &QuantumState,
    ) -> Result<SwapTestCircuit, QuantumError> {
        // Build gate sequence: ~30 gates, depth <50
        // Swap test circuit for fidelity measurement
        todo!()
    }
}

#[async_trait::async_trait]
impl QuantumDevice for IBMDevice {
    async fn measure_fidelity(
        &self,
        candidate: &QuantumState,
        target: &QuantumState,
        n_shots: usize,
    ) -> Result<f32, QuantumError> {
        // 1. Submit circuit
        let job_id = self.submit_swap_test(candidate, target).await?;
        
        // 2. Wait for result (with timeout)
        let results = self.wait_for_results(&job_id, Duration::from_secs(300)).await?;
        
        // 3. Extract fidelity from measurement outcomes
        let fidelity = self.compute_fidelity(&results, n_shots);
        
        Ok(fidelity)
    }
}
```

**Tests:**
```rust
#[tokio::test]
#[ignore]  // Requires real API key
async fn test_ibm_device_smoke_test() {
    let api_key = std::env::var("IBM_API_KEY").expect("IBM_API_KEY env var");
    let device = IBMDevice::new(
        api_key,
        "ibm-q".into(),
        "open".into(),
        "main".into(),
    ).await.unwrap();
    
    let status = device.status().await.unwrap();
    assert!(status.is_available);
}

#[test]
fn test_swap_test_circuit_valid_depth() {
    let device = IBMDevice::new(...).await.unwrap();
    let circuit = device.build_swap_test_circuit(&state1, &state2).unwrap();
    
    assert!(circuit.depth < 100);  // NISQ constraint
    assert!(circuit.n_qubits <= 20);
}
```

---

### 4. `src/integration/fugue_evo_bridge.rs` — fugue-evo Integration

```rust
use fugue_evo::*;

pub struct QuantumFitness {
    device: Arc<dyn QuantumDevice>,
    encoder: AudioEncoder,
    target_state: QuantumState,
}

impl QuantumFitness {
    pub fn new(
        device: Arc<dyn QuantumDevice>,
        encoder: AudioEncoder,
        target_audio: &[f32],
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let target_state = encoder.encode(target_audio)?;
        
        Ok(Self {
            device,
            encoder,
            target_state,
        })
    }
}

/// Implement fugue-evo's Fitness trait
impl Fitness for QuantumFitness {
    fn evaluate(&self, genome: &Trace) -> f64 {
        // 1. Extract patch parameters
        let patch = patch_from_genome(genome);
        
        // 2. Synthesize audio
        let audio = match quiver::synthesize(&patch) {
            Ok(audio) => audio,
            Err(_) => return 0.0,  // Synthesis failed
        };
        
        // 3. Encode audio
        let candidate_state = match self.encoder.encode(&audio) {
            Ok(state) => state,
            Err(_) => return 0.0,  // Encoding failed
        };
        
        // 4. Measure fidelity (with fallback)
        match self.device.measure_fidelity(
            &candidate_state,
            &self.target_state,
            512,  // n_shots
        ) {
            Ok(fidelity) => fidelity as f64,
            Err(_) => {
                // Fallback: classical evaluation
                classical_fft_distance(&audio, &self.target_audio) as f64
            }
        }
    }
}
```

**Tests:**
```rust
#[test]
fn test_quantum_fitness_with_mock_device() {
    let mock_device = Arc::new(MockQuantumDevice::new());
    let encoder = AudioEncoder::new(EncodingType::Harmonic);
    let target_audio = vec![0.1; 100];
    
    let fitness = QuantumFitness::new(mock_device, encoder, &target_audio).unwrap();
    
    // Create genome representing a simple patch
    let genome = genome_from_patch(&simple_patch());
    
    let f = fitness.evaluate(&genome);
    assert!(f >= 0.0 && f <= 1.0);
}

#[test]
fn test_fallback_to_classical() {
    let failing_device = Arc::new(FailingDevice::new());
    let fitness = QuantumFitness::new(failing_device, ...).unwrap();
    
    // Quantum device fails → falls back to classical
    let f = fitness.evaluate(&genome);
    assert!(f >= 0.0);  // Classical fallback works
}
```

---

## Success Criteria

### Compilation & Safety
- [ ] Compiles with zero warnings (Clippy, Rustfmt)
- [ ] No unsafe code (or justified with comments + tests)
- [ ] All errors handled (Result types used correctly)

### Functionality
- [ ] Audio encoding works (all 3 methods)
- [ ] QuantumDevice trait works with ≥2 real backends
- [ ] Swap test circuit has depth < 100 gates
- [ ] fugue-evo integration seamless
- [ ] Classical fallback works when quantum fails

### Testing
- [ ] >80% code coverage
- [ ] Unit tests pass locally
- [ ] Integration tests pass with mock device
- [ ] Real hardware tests can pass (with API credentials)

### Performance
- [ ] Zero allocation in hot paths (fitness evaluation)
- [ ] Circuit submission latency < 1s
- [ ] Measurement time scales with n_shots (linear)

---

## Testing Strategy

**Unit tests:** Mock device, determinism, edge cases  
**Integration tests:** Mock + real backend (with credentials)  
**Validation tests:** Benchmark vs classical baseline  
**Real hardware tests:** IBM or IonQ (optional, requires API key)

---

## Timeline

| Week | Phase | Deliverables |
|------|-------|-------------|
| 1 | Trait design + device.rs | QuantumDevice trait, mock impl, tests |
| 2 | Audio encoding | All 3 encoders, unit tests |
| 2-3 | IBM backend | IBM API client, circuit builder |
| 3 | IonQ backend | IonQ API client |
| 4 | Integration | fugue-evo bridge, quiver adapter |
| 5 | Validation | Real benchmarks, fallback testing |
| 6 | Docs | Publishable documentation |

---

## Risk Mitigation

**Risk:** Quantum hardware API changes  
**Mitigation:** Trait-based design, easy to update one backend

**Risk:** NISQ noise kills speedup  
**Mitigation:** Measure real performance, document limitations honestly

**Risk:** Circuit depth too deep for current hardware  
**Mitigation:** Start with harmonic encoding (3-4 qubits), scale up carefully

---

This is production code, not a toy. Real Rust, real hardware integration, real validation.
