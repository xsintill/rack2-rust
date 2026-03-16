use crate::graph::Cable;
use crate::graph::Graph;
use crate::param::Param;
use crate::patch::ModuleDef;
use crate::patch::Patch;
use crate::port::Port;
use crate::port::PortKind;
use crate::time::SampleClock;
use crate::types::BlockSize;
use crate::types::SampleRate;

#[test]
fn test_types() {
    let sr = SampleRate(44100);
    assert_eq!(sr.0, 44100);
    let bs = BlockSize(256);
    assert_eq!(bs.0, 256);
}

#[test]
fn test_param_default() {
    let p = Param::default();
    assert_eq!(p.value, 0.0);
}

#[test]
fn test_port_default() {
    let p = Port::default();
    assert!(matches!(p.kind, PortKind::Audio));
    assert_eq!(p.channels, 1);
}

#[test]
fn test_patch_default() {
    let p = Patch::default();
    assert_eq!(p.name, "");
    assert!(p.modules.is_empty());
    assert!(p.cables.is_empty());
}

#[test]
fn test_module_def() {
    let m = ModuleDef {
        id: 1,
        kind: "test".to_string(),
        params: Default::default(),
        row: 0,
        position: 0,
        bypassed: false,
    };
    assert_eq!(m.id, 1);
    assert_eq!(m.kind, "test");
}

#[test]
fn test_graph_default() {
    let g = Graph::default();
    assert!(g.order.is_empty());
    assert!(g.cables.is_empty());
}

#[test]
fn test_cable() {
    let c = Cable { from_module: 1, from_port: 0, to_module: 2, to_port: 0, color: "".to_string() };
    assert_eq!(c.from_module, 1);
}

#[test]
fn test_sample_clock() {
    let mut c = SampleClock::default();
    assert_eq!(c.samples, 0);
    c.advance(100);
    assert_eq!(c.samples, 100);
}
