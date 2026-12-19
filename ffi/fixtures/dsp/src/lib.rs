/// Apply half gain to one render quantum.
pub fn attenuate(samples: Vec<f32>) -> Vec<f32> {
	samples.into_iter().map(|sample| sample * 0.5).collect()
}
