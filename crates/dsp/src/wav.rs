//! Lecture / écriture WAV (hors temps réel).

use std::path::Path;

use crate::{Error, Result};

fn wav_err(path: &Path) -> impl Fn(hound::Error) -> Error + '_ {
    move |source| Error::Wav { path: path.display().to_string(), source }
}

/// Lit un WAV (entier 8–32 bits ou flottant 32 bits) et le mixe en mono. Renvoie (samples, rate).
pub fn read_mono(path: &Path) -> Result<(Vec<f32>, u32)> {
    let mut r = hound::WavReader::open(path).map_err(wav_err(path))?;
    let spec = r.spec();
    let ch = spec.channels.max(1) as usize;
    let interleaved: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => r.samples::<f32>().collect::<std::result::Result<_, _>>(),
        hound::SampleFormat::Int => {
            let scale = 1.0 / (1u64 << (spec.bits_per_sample - 1)) as f32;
            r.samples::<i32>().map(|s| s.map(|v| v as f32 * scale)).collect()
        }
    }
    .map_err(wav_err(path))?;
    let mono = interleaved.chunks(ch).map(|f| f.iter().sum::<f32>() / ch as f32).collect();
    Ok((mono, spec.sample_rate))
}

/// Écrit un WAV mono flottant 32 bits : un rendu, ou un fichier d'essai. Un enregistrement de
/// calibration passe par [`encode_mono`] et l'écriture sûre de `library::save`.
pub fn write_mono(path: &Path, samples: &[f32], sample_rate: u32) -> Result<()> {
    let file = std::fs::File::create(path).map_err(|e| wav_err(path)(e.into()))?;
    write_to(std::io::BufWriter::new(file), samples, sample_rate).map_err(wav_err(path))
}

/// Les octets du même WAV, en mémoire.
pub fn encode_mono(samples: &[f32], sample_rate: u32) -> Result<Vec<u8>> {
    let mut out = std::io::Cursor::new(Vec::new());
    write_to(&mut out, samples, sample_rate).map_err(wav_err(Path::new("enregistrement")))?;
    Ok(out.into_inner())
}

fn write_to(
    out: impl std::io::Write + std::io::Seek,
    samples: &[f32],
    sample_rate: u32,
) -> std::result::Result<(), hound::Error> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut w = hound::WavWriter::new(out, spec)?;
    for s in samples {
        w.write_sample(*s)?;
    }
    w.finalize()
}
