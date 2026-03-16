pub mod types {
    pub type ModuleId = u32;
    pub type PortId = u32;

    #[derive(Copy, Clone, Debug)]
    pub struct SampleRate(pub u32);

    #[derive(Copy, Clone, Debug)]
    pub struct BlockSize(pub usize);
}

pub mod param {
    #[derive(Copy, Clone, Debug)]
    pub struct Param {
        pub value: f32,
    }

    impl Default for Param {
        fn default() -> Self {
            Self { value: 0.0 }
        }
    }
}

pub mod port {
    #[derive(Copy, Clone, Debug, PartialEq, Eq)]
    pub enum PortKind {
        Audio,
        Control,
    }

    #[derive(Clone, Debug)]
    pub struct Port {
        pub kind: PortKind,
        pub channels: usize,
    }

    impl Default for Port {
        fn default() -> Self {
            Self { kind: PortKind::Audio, channels: 1 }
        }
    }
}

pub mod patch {
    use super::graph::Cable;
    use super::types::ModuleId;
    use serde::{Deserialize, Serialize};
    use std::collections::HashMap;

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ModuleDef {
        pub id: ModuleId,
        pub kind: String,
        #[serde(default)]
        pub params: HashMap<String, f32>,
        #[serde(default)]
        pub row: usize,
        #[serde(default)]
        pub position: usize,
        #[serde(default)]
        pub bypassed: bool,
    }

    #[derive(Debug, Default, Clone, Serialize, Deserialize)]
    pub struct Patch {
        #[serde(default)]
        pub name: String,
        pub modules: Vec<ModuleDef>,
        pub cables: Vec<Cable>,
    }
}

pub mod graph {
    use super::types::{ModuleId, PortId};
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Cable {
        pub from_module: ModuleId,
        pub from_port: PortId,
        pub to_module: ModuleId,
        pub to_port: PortId,
        #[serde(default)]
        pub color: String,
    }

    #[derive(Debug, Default, Clone)]
    pub struct Graph {
        pub order: Vec<ModuleId>,
        pub cables: Vec<Cable>,
    }
}

pub mod time {
    #[derive(Copy, Clone, Debug, Default)]
    pub struct SampleClock {
        pub samples: u64,
    }

    impl SampleClock {
        pub fn advance(&mut self, n: u64) {
            self.samples += n;
        }
    }
}

#[cfg(test)]
#[path = "lib.test.rs"]
mod tests;
