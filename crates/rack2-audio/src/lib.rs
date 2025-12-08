pub trait AudioBackend {
    fn start(&mut self) -> Result<(), String>;
    fn stop(&mut self) -> Result<(), String>;
}

pub mod offline {
    use crate::AudioBackend;
    use rack2_engine::Engine;

    pub struct OfflineBackend<'a> {
        pub engine: &'a mut Engine,
        pub blocks: usize,
    }

    impl<'a> OfflineBackend<'a> {
        pub fn new(engine: &'a mut Engine, blocks: usize) -> Self {
            Self { engine, blocks }
        }
    }

    impl<'a> AudioBackend for OfflineBackend<'a> {
        fn start(&mut self) -> Result<(), String> {
            for _ in 0..self.blocks {
                self.engine.process_block();
            }
            Ok(())
        }
        fn stop(&mut self) -> Result<(), String> {
            Ok(())
        }
    }
}
