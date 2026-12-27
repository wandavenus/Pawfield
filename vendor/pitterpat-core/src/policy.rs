pub const OBS: usize = 32;
pub const ACT: usize = 17;
pub const HIDDEN: usize = 32;
pub const PARAMS: usize = (OBS + 1) * HIDDEN + (HIDDEN + 1) * HIDDEN + (HIDDEN + 1) * ACT;

#[derive(Clone, Debug)]
pub struct Policy {
    pub weights: Vec<f32>,
}

impl Policy {
    pub fn new(weights: Vec<f32>) -> Policy {
        assert_eq!(weights.len(), PARAMS);
        Policy { weights }
    }

    pub fn zero() -> Policy {
        Policy::new(vec![0.0; PARAMS])
    }

    pub fn act(&self, obs: &[f32; OBS]) -> [f32; ACT] {
        let mut a = [0.0; HIDDEN];
        let mut b = [0.0; HIDDEN];
        let mut out = [0.0; ACT];
        let (l1, rest) = self.weights.split_at((OBS + 1) * HIDDEN);
        let (l2, l3) = rest.split_at((HIDDEN + 1) * HIDDEN);
        layer(l1, obs, &mut a);
        layer(l2, &a, &mut b);
        layer(l3, &b, &mut out);
        out
    }

    pub fn encode(&self) -> Vec<u8> {
        let peak = self.weights.iter().fold(1e-6f32, |a, w| a.max(w.abs()));
        let mut out = peak.to_le_bytes().to_vec();
        for w in &self.weights {
            out.extend(((w / peak * 32767.0).round() as i16).to_le_bytes());
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> Option<Policy> {
        if bytes.len() != 4 + PARAMS * 2 {
            return None;
        }
        let peak = f32::from_le_bytes(bytes[..4].try_into().ok()?);
        let weights = bytes[4..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| i16::from_le_bytes(*c) as f32 / 32767.0 * peak)
            .collect();
        Some(Policy::new(weights))
    }
}

fn layer(weights: &[f32], input: &[f32], out: &mut [f32]) {
    for (row, o) in weights.chunks_exact(input.len() + 1).zip(out) {
        let (w, bias) = row.split_at(input.len());
        let mut lanes = [0.0f32; 8];
        let (wide, rest) = w.as_chunks::<8>();
        let (inputs, spare) = input.as_chunks::<8>();
        for (w, x) in wide.iter().zip(inputs) {
            for i in 0..8 {
                lanes[i] += w[i] * x[i];
            }
        }
        let tail: f32 = rest.iter().zip(spare).map(|(w, x)| w * x).sum();
        let s = lanes.iter().sum::<f32>() + tail + bias[0];
        *o = squash(s);
    }
}

fn squash(x: f32) -> f32 {
    let x = x.clamp(-4.97, 4.97);
    let x2 = x * x;
    x * (135135.0 + x2 * (17325.0 + x2 * (378.0 + x2)))
        / (135135.0 + x2 * (62370.0 + x2 * (3150.0 + x2 * 28.0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squash_tracks_tanh() {
        for i in -60..60 {
            let x = i as f32 * 0.1;
            assert!((squash(x) - x.tanh()).abs() < 1e-3);
        }
    }

    #[test]
    fn stored_policies_behave_like_the_originals() {
        let w = (0..PARAMS).map(|i| ((i * 37 % 101) as f32 - 50.0) * 0.004).collect();
        let p = Policy::new(w);
        let q = Policy::decode(&p.encode()).unwrap();
        let obs = std::array::from_fn(|i| (i as f32 * 0.7).sin());
        for (a, b) in p.act(&obs).iter().zip(q.act(&obs)) {
            assert!((a - b).abs() < 1e-3);
        }
    }

    #[test]
    fn truncated_files_are_rejected() {
        assert!(Policy::decode(&[0; 12]).is_none());
    }
}
