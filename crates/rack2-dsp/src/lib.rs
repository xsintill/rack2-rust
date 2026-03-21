pub mod signal {
    #[derive(Copy, Clone, Default, Debug)]
    pub struct Frame(pub f32, pub f32);
}

pub mod amp;
pub mod distortion;
pub mod dr909;
pub mod env;
pub mod filter;
pub mod lfo;
pub mod midi;
pub mod mixer;
pub mod osc;
pub mod output;
pub mod seq;
pub mod util;
