//! Localized “holographic” memory: one compressed tensor + `.utah` persistence.
//! Full learned embeddings can plug into `text_to_tensor` later; the default path
//! is deterministic and runs without downloading model weights.

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;

use bincode::{deserialize, serialize};
use candle_core::{DType, Device, Tensor};
use serde::{Deserialize, Serialize};
use thiserror::Error;

const BRAIN_ROWS: usize = 1;
const BRAIN_COLS: usize = 1024;
const FILE_MAGIC: &[u8; 5] = b"UTAH\0";

#[derive(Debug, Error)]
pub enum BrainError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("candle: {0}")]
    Candle(#[from] candle_core::Error),
    #[error("corrupt brain file")]
    Corrupt,
}

#[derive(Serialize, Deserialize)]
struct UtahDiskV1 {
    /// Flat row-major `rows * cols` tensor payload.
    data: Vec<f32>,
}

pub struct HolographicBrain {
    brain_file_path: String,
    active_tensor: Tensor,
    device: Device,
}

impl HolographicBrain {
    pub fn ignite(path: &str) -> Result<Self, BrainError> {
        log::info!("igniting holographic brain at {path}…");

        let device = pick_device();
        let tensor = if Path::new(path).exists() {
            Self::load_from_disk(path, &device)?
        } else {
            Tensor::zeros((BRAIN_ROWS, BRAIN_COLS), DType::F32, &device)?
        };

        Ok(Self {
            brain_file_path: path.to_string(),
            active_tensor: tensor,
            device,
        })
    }

    /// Fold new experience into the active tensor and flush to disk.
    pub fn absorb_memory(&mut self, text_input: &str) -> Result<(), BrainError> {
        let new_embedding = self.text_to_tensor(text_input)?;
        self.active_tensor = self.active_tensor.broadcast_add(&new_embedding)?;
        self.sync_to_disk()?;
        Ok(())
    }

    /// Deterministic pseudo-embedding: fixed width, reproducible, no network.
    /// Swap this for a Candle MiniLM (or similar) pipeline when weights are available.
    fn text_to_tensor(&self, text: &str) -> Result<Tensor, BrainError> {
        let mut v = vec![0f32; BRAIN_COLS];
        let bytes = text.as_bytes();
        for (i, chunk) in v.iter_mut().enumerate() {
            let mut h: u64 = 0x9E37_79B9_7F4A_7C15 ^ (i as u64);
            for (j, b) in bytes.iter().enumerate() {
                h = h.wrapping_add(*b as u64).wrapping_mul(0x85EB_CA77_C2B2_AE63);
                h ^= (j as u64).wrapping_mul(0xC2B2_AE63_85EB_CA77);
            }
            // map u64 → [-1, 1]
            let x = (h as f64 / u64::MAX as f64) * 2.0 - 1.0;
            *chunk = x as f32;
        }
        // light L2 normalize for stable folding magnitudes
        let norm: f32 = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
        for x in &mut v {
            *x /= norm;
        }
        Ok(Tensor::from_vec(v, (BRAIN_ROWS, BRAIN_COLS), &self.device)?)
    }

    fn load_from_disk(path: &str, device: &Device) -> Result<Tensor, BrainError> {
        let mut f = File::open(path)?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf)?;
        if buf.len() < FILE_MAGIC.len() {
            return Err(BrainError::Corrupt);
        }
        if &buf[..FILE_MAGIC.len()] != FILE_MAGIC {
            return Err(BrainError::Corrupt);
        }
        let payload = &buf[FILE_MAGIC.len()..];
        let disk: UtahDiskV1 = deserialize(payload).map_err(|_| BrainError::Corrupt)?;
        if disk.data.len() != BRAIN_ROWS * BRAIN_COLS {
            return Err(BrainError::Corrupt);
        }
        Ok(Tensor::from_vec(disk.data, (BRAIN_ROWS, BRAIN_COLS), device)?)
    }

    fn sync_to_disk(&self) -> Result<(), BrainError> {
        let flat = self.active_tensor.flatten_all()?.to_vec1::<f32>()?;
        let disk = UtahDiskV1 { data: flat };
        let payload = serialize(&disk).map_err(|_| BrainError::Corrupt)?;

        let mut f = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&self.brain_file_path)?;
        f.write_all(FILE_MAGIC)?;
        f.write_all(&payload)?;
        f.sync_all()?;
        Ok(())
    }

    /// Last folded state (for downstream inference / debugging).
    pub fn active_slice(&self) -> Result<Vec<f32>, BrainError> {
        Ok(self.active_tensor.flatten_all()?.to_vec1::<f32>()?)
    }
}

fn pick_device() -> Device {
    // Default seed is CPU-only so `cargo run` works everywhere; switch to `Device::new_cuda(0)`
    // when you build Candle with CUDA enabled on your machine.
    Device::Cpu
}
