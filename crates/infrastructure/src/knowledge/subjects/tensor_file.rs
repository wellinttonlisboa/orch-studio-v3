//! [`TensorFile`].

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use ndarray::{Array1, Array2};
use serde::Deserialize;

/// Longer than the description of any model of this kind.
const LONGEST_HEADER: u64 = 10 * 1024 * 1024;

#[derive(Deserialize)]
struct Tensor {
    dtype: String,
    shape: Vec<usize>,
    data_offsets: [u64; 2],
}

/// Numbers of a model in the format `safetensors`: a description in JSON, and then the numbers.
/// Only what is asked for comes to the memory.
pub(super) struct TensorFile {
    file: Mutex<File>,
    begins: u64,
    tensors: HashMap<String, Tensor>,
}

fn broken(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("the model has no valid {what}"))
}

impl TensorFile {
    pub(super) fn open(path: &Path) -> io::Result<Self> {
        let mut file = File::open(path)?;
        let mut size = [0; 8];
        file.read_exact(&mut size)?;
        let size = u64::from_le_bytes(size);
        if size > LONGEST_HEADER {
            return Err(broken("header"));
        }
        let mut header = Vec::new();
        file.by_ref().take(size).read_to_end(&mut header)?;
        let all: HashMap<String, serde_json::Value> = serde_json::from_slice(&header)?;
        let tensors = all.into_iter().filter(|(name, _)| name != "__metadata__");
        let tensors = tensors.map(|(name, own)| Ok((name, serde_json::from_value(own)?)));
        let tensors = tensors.collect::<serde_json::Result<_>>()?;
        Ok(Self { file: Mutex::new(file), begins: 8 + size, tensors })
    }

    fn find(&self, name: &str, dimensions: usize) -> io::Result<&Tensor> {
        let own = self.tensors.get(name).ok_or_else(|| broken(name))?;
        let count: usize = own.shape.iter().product();
        let [start, end] = own.data_offsets;
        let fits = end.checked_sub(start) == Some(count as u64 * 4);
        if own.dtype == "F32" && own.shape.len() == dimensions && fits {
            Ok(own)
        } else {
            Err(broken(name))
        }
    }

    fn read(&self, from: u64, count: usize) -> io::Result<Vec<f32>> {
        let mut bytes = vec![0; count * 4];
        {
            let mut file = self.file.lock().unwrap_or_else(PoisonError::into_inner);
            file.seek(SeekFrom::Start(self.begins + from))?;
            file.read_exact(&mut bytes)?;
        }
        Ok(bytes.as_chunks::<4>().0.iter().map(|own| f32::from_le_bytes(*own)).collect())
    }

    pub(super) fn line(&self, name: &str) -> io::Result<Array1<f32>> {
        let own = self.find(name, 1)?;
        Ok(Array1::from_vec(self.read(own.data_offsets[0], own.shape[0])?))
    }

    pub(super) fn table(&self, name: &str) -> io::Result<Array2<f32>> {
        let own = self.find(name, 2)?;
        let shape = (own.shape[0], own.shape[1]);
        let numbers = self.read(own.data_offsets[0], shape.0 * shape.1)?;
        Array2::from_shape_vec(shape, numbers).map_err(|_| broken(name))
    }

    /// Some lines of a table that is too large to have whole.
    pub(super) fn rows(&self, name: &str, rows: &[u32]) -> io::Result<Array2<f32>> {
        let own = self.find(name, 2)?;
        let (count, width) = (own.shape[0], own.shape[1]);
        let mut numbers = Vec::with_capacity(rows.len() * width);
        for row in rows {
            let row = *row as usize;
            if row >= count {
                return Err(broken(name));
            }
            numbers.extend(self.read(own.data_offsets[0] + (row * width * 4) as u64, width)?);
        }
        Array2::from_shape_vec((rows.len(), width), numbers).map_err(|_| broken(name))
    }
}
