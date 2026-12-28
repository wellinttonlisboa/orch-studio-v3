//! [`TextEncoder`].

use std::io;
use std::path::Path;

use ndarray::{Array1, Array2, Axis, s};

use super::tensor_file::TensorFile;

const WORDS: &str = "embeddings.word_embeddings.weight";
/// Of the layer normalization of the models of this kind.
const TINY: f32 = 1e-12;

struct Linear {
    /// Turned, so that a line times it gives a line.
    weight: Array2<f32>,
    bias: Array1<f32>,
}

impl Linear {
    fn read(file: &TensorFile, name: &str) -> io::Result<Self> {
        let weight = file.table(&format!("{name}.weight"))?;
        let weight = weight.t().as_standard_layout().into_owned();
        Ok(Self { weight, bias: file.line(&format!("{name}.bias"))? })
    }

    fn of(&self, lines: &Array2<f32>) -> Array2<f32> {
        lines.dot(&self.weight) + &self.bias
    }
}

struct Norm {
    scale: Array1<f32>,
    shift: Array1<f32>,
}

impl Norm {
    fn read(file: &TensorFile, name: &str) -> io::Result<Self> {
        let scale = file.line(&format!("{name}.weight"))?;
        Ok(Self { scale, shift: file.line(&format!("{name}.bias"))? })
    }

    fn of(&self, mut lines: Array2<f32>) -> Array2<f32> {
        for mut line in lines.rows_mut() {
            let mean = line.mean().unwrap_or_default();
            line -= mean;
            let spread = (line.mapv(|own| own * own).mean().unwrap_or_default() + TINY).sqrt();
            line /= spread;
            line *= &self.scale;
            line += &self.shift;
        }
        lines
    }
}

struct Layer {
    query: Linear,
    key: Linear,
    value: Linear,
    joined: Linear,
    after_attention: Norm,
    wide: Linear,
    narrow: Linear,
    after_all: Norm,
}

impl Layer {
    fn read(file: &TensorFile, place: usize) -> io::Result<Self> {
        let name = |part: &str| format!("encoder.layer.{place}.{part}");
        Ok(Self {
            query: Linear::read(file, &name("attention.self.query"))?,
            key: Linear::read(file, &name("attention.self.key"))?,
            value: Linear::read(file, &name("attention.self.value"))?,
            joined: Linear::read(file, &name("attention.output.dense"))?,
            after_attention: Norm::read(file, &name("attention.output.LayerNorm"))?,
            wide: Linear::read(file, &name("intermediate.dense"))?,
            narrow: Linear::read(file, &name("output.dense"))?,
            after_all: Norm::read(file, &name("output.LayerNorm"))?,
        })
    }

    fn of(&self, lines: Array2<f32>, heads: usize) -> Array2<f32> {
        let (query, key, value) =
            (self.query.of(&lines), self.key.of(&lines), self.value.of(&lines));
        let width = lines.ncols() / heads;
        let scale = f32::from(u16::try_from(width).unwrap_or(u16::MAX)).sqrt();
        let mut seen = Array2::zeros(lines.raw_dim());
        for head in 0..heads {
            let own = s![.., head * width..(head + 1) * width];
            let mut weights = query.slice(own).dot(&key.slice(own).t()) / scale;
            for mut row in weights.rows_mut() {
                let most = row.fold(f32::NEG_INFINITY, |one, two| one.max(*two));
                row.mapv_inplace(|own| (own - most).exp());
                let sum = row.sum();
                row /= sum;
            }
            seen.slice_mut(own).assign(&weights.dot(&value.slice(own)));
        }
        let lines = self.after_attention.of(self.joined.of(&seen) + &lines);
        let wide = self.wide.of(&lines).mapv(gelu);
        self.after_all.of(self.narrow.of(&wide) + &lines)
    }
}

fn gelu(own: f32) -> f32 {
    0.5 * own * (1.0 + libm::erff(own * std::f32::consts::FRAC_1_SQRT_2))
}

/// A model of the family BERT, that turns a text into one line of numbers: the middle of what it
/// tells about each word.
pub(super) struct TextEncoder {
    file: TensorFile,
    places: Array2<f32>,
    /// Of the first text. There is never a second one.
    kind: Array1<f32>,
    before: Norm,
    layers: Vec<Layer>,
    heads: usize,
}

impl TextEncoder {
    pub(super) fn read(path: &Path, layers: usize, heads: usize) -> io::Result<Self> {
        let file = TensorFile::open(path)?;
        let kinds = file.rows("embeddings.token_type_embeddings.weight", &[0])?;
        Ok(Self {
            places: file.table("embeddings.position_embeddings.weight")?,
            kind: kinds.row(0).to_owned(),
            before: Norm::read(&file, "embeddings.LayerNorm")?,
            layers: (0..layers).map(|own| Layer::read(&file, own)).collect::<io::Result<_>>()?,
            heads,
            file,
        })
    }

    /// The longest text, in the words of the model.
    pub(super) fn longest(&self) -> usize {
        self.places.nrows()
    }

    pub(super) fn subject_of(&self, words: &[u32]) -> io::Result<Vec<f32>> {
        let words = &words[..words.len().min(self.longest())];
        let own = self.file.rows(WORDS, words)?;
        let own = own + self.places.slice(s![..words.len(), ..]) + &self.kind;
        let first = self.before.of(own);
        let lines = self.layers.iter().fold(first, |lines, layer| layer.of(lines, self.heads));
        let mut all = lines.mean_axis(Axis(0)).unwrap_or_default();
        let length = all.mapv(|own| own * own).sum().sqrt().max(f32::MIN_POSITIVE);
        all /= length;
        Ok(all.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(serde::Deserialize)]
    struct Told {
        ids: Vec<u32>,
        vector: Vec<f32>,
    }

    /// The numbers come from another implementation of the same model (`FlaxBertModel` of the
    /// library transformers), with weights by chance.
    #[test]
    fn it_tells_the_same_as_the_reference() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/text_encoder");
        let model = TextEncoder::read(&folder.join("tiny.safetensors"), 2, 3).expect("model");
        let told = std::fs::read(folder.join("tiny.json")).expect("told");
        for Told { ids, vector } in serde_json::from_slice::<Vec<Told>>(&told).expect("json") {
            let own = model.subject_of(&ids).expect("subject");
            let far = own.iter().zip(&vector).map(|(one, two)| (one - two).abs());
            assert!(far.fold(0.0, f32::max) < 1e-4, "{own:?}\n{vector:?}");
        }
        assert!(model.subject_of(&[99]).is_err());
    }
}
