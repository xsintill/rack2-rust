use super::*;
use crate::settings_manager::AppSettings;
use egui::{Context, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use rack2_core::graph::Cable;
use rack2_plugin_api::Module;
use std::collections::HashMap;

struct MockModule {
    name: String,
    params: Vec<f32>,
    inputs: Vec<Vec<f32>>,
    outputs: Vec<Vec<f32>>,
}

impl MockModule {
    fn new(num_params: usize, num_inputs: usize, num_outputs: usize) -> Self {
        Self {
            name: "Mock".to_string(),
            params: vec![0.5; num_params],
            inputs: vec![vec![0.0; 128]; num_inputs],
            outputs: vec![vec![0.0; 128]; num_outputs],
        }
    }

    fn new_sequencer() -> Self {
        Self {
            name: "Sequencer".to_string(),
            params: vec![0.5; 8],
            inputs: vec![vec![0.0; 128]; 2],
            outputs: vec![vec![0.0; 128]; 2],
        }
    }
}

impl Module for MockModule {
    fn name(&self) -> &str {
        &self.name
    }
    fn num_inputs(&self) -> usize {
        self.inputs.len()
    }
    fn num_outputs(&self) -> usize {
        self.outputs.len()
    }
    fn num_params(&self) -> usize {
        self.params.len()
    }
    fn get_input_buffer(&mut self, port: usize) -> Option<&mut [f32]> {
        self.inputs.get_mut(port).map(|v| v.as_mut_slice())
    }
    fn get_output_buffer(&mut self, port: usize) -> Option<&mut [f32]> {
        self.outputs.get_mut(port).map(|v| v.as_mut_slice())
    }
    fn get_param(&self, param: usize) -> f32 {
        self.params[param]
    }
    fn set_param(&mut self, param: usize, value: f32) {
        self.params[param] = value;
    }
    fn param_quantize_step(&self, _param: usize) -> Option<f32> {
        Some(0.1)
    }
}

#[allow(clippy::too_many_arguments)]
fn create_render_ctx<'a>(
    module_drag: &'a mut Option<ModuleDragState>,
    port_locations: &'a mut HashMap<(usize, bool, usize), Pos2>,
    hovered_port: &'a mut Option<(usize, bool, usize)>,
    port_interaction_active: &'a mut bool,
    cables: &'a [Cable],
    cable_actions: &'a mut Vec<CableAction>,
    drag_state: &'a mut Option<DragState>,
    drag_success: &'a mut bool,
    selected_cable: &'a mut Option<usize>,
    selected_modules: &'a mut std::collections::HashSet<usize>,
    is_dirty: &'a mut bool,
    visual_positions: &'a [(usize, usize)],
    undo_param_change: &'a mut Option<(usize, usize, f32)>,
    settings: &'a mut AppSettings,
) -> RenderContext<'a> {
    RenderContext {
        zoom: 1.0,
        module_drag,
        port_locations,
        hovered_port,
        port_interaction_active,
        cables_snapshot: cables,
        cable_actions,
        drag_state,
        drag_success,
        selected_cable,
        selected_modules,
        is_dirty,
        visual_positions,
        undo_param_change,
        show_tooltips: true,
        rack_brightness: 1.0,
        halo_brightness: 0.25,
        settings,
    }
}

#[test]
fn test_draw_module_header_drag() {
    let ctx = Context::default();

    // Frame 1: Move to position
    let mut input = RawInput::default();
    input.events.push(Event::PointerMoved(Pos2::new(50.0, 20.0)));
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 0, 0);
            let mut dummy_md = None;
            let mut dummy_pl = HashMap::new();
            let mut dummy_hp = None;
            let mut dummy_pia = false;
            let mut dummy_ca = Vec::new();
            let mut dummy_ds = None;
            let mut dummy_suc = false;
            let mut dummy_sc = None;
            let mut dummy_id = false;
            let mut dummy_up = None;
            let mut dummy_selection = std::collections::HashSet::new();
            let mut settings = AppSettings::default();
            let mut ctx = create_render_ctx(
                &mut dummy_md,
                &mut dummy_pl,
                &mut dummy_hp,
                &mut dummy_pia,
                &[],
                &mut dummy_ca,
                &mut dummy_ds,
                &mut dummy_suc,
                &mut dummy_sc,
                &mut dummy_selection,
                &mut dummy_id,
                &[(0, 0)],
                &mut dummy_up,
                &mut settings,
            );
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 200.0)),
                false,
                &mut ctx,
            );
        });
    });

    // Frame 2: Press
    let mut input = RawInput::default();
    input.events.push(Event::PointerButton {
        pos: Pos2::new(50.0, 20.0),
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::default(),
    });
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 0, 0);
            let mut dummy_md = None;
            let mut dummy_pl = HashMap::new();
            let mut dummy_hp = None;
            let mut dummy_pia = false;
            let mut dummy_ca = Vec::new();
            let mut dummy_ds = None;
            let mut dummy_suc = false;
            let mut dummy_sc = None;
            let mut dummy_id = false;
            let mut dummy_up = None;
            let mut dummy_selection = std::collections::HashSet::new();
            let mut settings = AppSettings::default();
            let mut ctx = create_render_ctx(
                &mut dummy_md,
                &mut dummy_pl,
                &mut dummy_hp,
                &mut dummy_pia,
                &[],
                &mut dummy_ca,
                &mut dummy_ds,
                &mut dummy_suc,
                &mut dummy_sc,
                &mut dummy_selection,
                &mut dummy_id,
                &[(0, 0)],
                &mut dummy_up,
                &mut settings,
            );
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 200.0)),
                false,
                &mut ctx,
            );
        });
    });

    // Frame 3: Drag
    let mut input = RawInput::default();
    input.events.push(Event::PointerMoved(Pos2::new(60.0, 30.0)));
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 0, 0);
            let mut module_drag = None;
            let mut dummy_pl = HashMap::new();
            let mut dummy_hp = None;
            let mut dummy_pia = false;
            let mut dummy_ca = Vec::new();
            let mut dummy_ds = None;
            let mut dummy_suc = false;
            let mut dummy_sc = None;
            let mut dummy_id = false;
            let mut dummy_up = None;
            let mut dummy_selection = std::collections::HashSet::new();
            let mut settings = AppSettings::default();
            let mut ctx = create_render_ctx(
                &mut module_drag,
                &mut dummy_pl,
                &mut dummy_hp,
                &mut dummy_pia,
                &[],
                &mut dummy_ca,
                &mut dummy_ds,
                &mut dummy_suc,
                &mut dummy_sc,
                &mut dummy_selection,
                &mut dummy_id,
                &[(0, 0)],
                &mut dummy_up,
                &mut settings,
            );
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 200.0)),
                false,
                &mut ctx,
            );

            assert!(ctx.module_drag.is_some());
        });
    });
}

#[test]
fn test_draw_module_sequencer() {
    let ctx = Context::default();
    let _ = ctx.run(RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new_sequencer();
            let mut dummy_md = None;
            let mut dummy_pl = HashMap::new();
            let mut dummy_hp = None;
            let mut dummy_pia = false;
            let mut dummy_ca = Vec::new();
            let mut dummy_ds = None;
            let mut dummy_suc = false;
            let mut dummy_sc = None;
            let mut dummy_id = false;
            let mut dummy_up = None;
            let mut dummy_selection = std::collections::HashSet::new();
            let mut settings = AppSettings::default();
            let mut render_ctx = create_render_ctx(
                &mut dummy_md,
                &mut dummy_pl,
                &mut dummy_hp,
                &mut dummy_pia,
                &[],
                &mut dummy_ca,
                &mut dummy_ds,
                &mut dummy_suc,
                &mut dummy_sc,
                &mut dummy_selection,
                &mut dummy_id,
                &[(0, 0)],
                &mut dummy_up,
                &mut settings,
            );
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(200.0, 400.0)),
                false,
                &mut render_ctx,
            );
        });
    });
}

#[test]
fn test_draw_module_cable_interactions() {
    let ctx = Context::default();
    let mut out_port_pos = Pos2::ZERO;
    let mut in_port_pos = Pos2::ZERO;

    // Frame 1: Get Layout
    let _ = ctx.run(RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 1, 1);
            let mut port_locations = HashMap::new();
            let mut dummy_md = None;
            let mut dummy_hp = None;
            let mut dummy_pia = false;
            let mut dummy_ca = Vec::new();
            let mut dummy_ds = None;
            let mut dummy_suc = false;
            let mut dummy_sc = None;
            let mut dummy_id = false;
            let mut dummy_up = None;
            let mut dummy_selection = std::collections::HashSet::new();
            let mut settings = AppSettings::default();
            let mut ctx = create_render_ctx(
                &mut dummy_md,
                &mut port_locations,
                &mut dummy_hp,
                &mut dummy_pia,
                &[],
                &mut dummy_ca,
                &mut dummy_ds,
                &mut dummy_suc,
                &mut dummy_sc,
                &mut dummy_selection,
                &mut dummy_id,
                &[],
                &mut dummy_up,
                &mut settings,
            );
            ctx.show_tooltips = true;
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 300.0)),
                false,
                &mut ctx,
            );

            if let Some(pos) = ctx.port_locations.get(&(0, false, 0)) {
                out_port_pos = *pos;
            }
            if let Some(pos) = ctx.port_locations.get(&(0, true, 0)) {
                in_port_pos = *pos;
            }
        });
    });

    // Frame 2: Remove Cable from Output
    // Existing cable from Output 0 -> Module 1 Input 0
    let cables = vec![Cable {
        from_module: 0,
        from_port: 0,
        to_module: 1,
        to_port: 0,
        color: "".to_string(),
    }];

    let mut input = RawInput::default();
    input.events.push(Event::PointerMoved(out_port_pos));
    input.events.push(Event::PointerButton {
        pos: out_port_pos,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::default(),
    });
    // Add a small move to trigger drag immediately in this frame if possible, or next
    input.events.push(Event::PointerMoved(out_port_pos + Vec2::new(5.0, 5.0)));

    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 1, 1);
            let mut dummy_pl = HashMap::new();
            let mut dummy_hp = None;
            let mut dummy_pia = false;
            let mut cable_actions = Vec::new();
            let mut drag_state = None;
            let mut dummy_md = None;
            let mut dummy_suc = false;
            let mut dummy_sc = None;
            let mut dummy_id = false;
            let mut dummy_up = None;
            let mut dummy_selection = std::collections::HashSet::new();
            let mut settings = AppSettings::default();
            let mut ctx = create_render_ctx(
                &mut dummy_md,
                &mut dummy_pl,
                &mut dummy_hp,
                &mut dummy_pia,
                &cables,
                &mut cable_actions,
                &mut drag_state,
                &mut dummy_suc,
                &mut dummy_sc,
                &mut dummy_selection,
                &mut dummy_id,
                &[],
                &mut dummy_up,
                &mut settings,
            );
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 300.0)),
                false,
                &mut ctx,
            );
        });
    });

    // Frame 3: Continue Drag (Ensure removal happened)
    let mut input = RawInput::default();
    input.events.push(Event::PointerMoved(out_port_pos + Vec2::new(10.0, 10.0)));
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 1, 1);
            let mut dummy_pl = HashMap::new();
            let mut dummy_hp = None;
            let mut dummy_pia = false;
            let mut cable_actions = Vec::new();
            let mut drag_state = None;
            let mut dummy_md = None;
            let mut dummy_suc = false;
            let mut dummy_sc = None;
            let mut dummy_id = false;
            let mut dummy_up = None;
            let mut dummy_selection = std::collections::HashSet::new();
            let mut settings = AppSettings::default();
            let mut ctx = create_render_ctx(
                &mut dummy_md,
                &mut dummy_pl,
                &mut dummy_hp,
                &mut dummy_pia,
                &cables,
                &mut cable_actions,
                &mut drag_state,
                &mut dummy_suc,
                &mut dummy_sc,
                &mut dummy_selection,
                &mut dummy_id,
                &[],
                &mut dummy_up,
                &mut settings,
            );
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 300.0)),
                false,
                &mut ctx,
            );

            assert!(!ctx.cable_actions.is_empty(), "Should have cable actions (remove)");
            assert!(ctx.drag_state.is_some(), "Should have drag state");
            if let Some(drag) = ctx.drag_state {
                // Dragging from the other end of the cable (Module 1, Input 0)
                // Wait, if we remove cable 0->1, we are holding the end that was at 0.
                // So we are dragging from 1 (input).
                assert_eq!(drag.from_module, 1);
                assert!(drag.from_is_input);
            }
        });
    });

    // Frame 4: Click to Select Cable
    let mut input = RawInput::default();
    input.events.push(Event::PointerButton {
        pos: in_port_pos,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::default(),
    });
    input.events.push(Event::PointerButton {
        pos: in_port_pos,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::default(),
    });

    // Cable connecting Module 1 Output 0 -> Module 0 Input 0
    let cables2 = vec![Cable {
        from_module: 1,
        from_port: 0,
        to_module: 0,
        to_port: 0,
        color: "".to_string(),
    }];

    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 1, 1);
            let mut dummy_pl = HashMap::new();
            let mut dummy_hp = None;
            let mut dummy_pia = false;
            let mut dummy_ca = Vec::new();
            let mut dummy_ds = None;
            let mut dummy_md = None;
            let mut dummy_suc = false;
            let mut selected_cable = None;
            let mut dummy_id = false;
            let mut dummy_up = None;
            let mut dummy_selection = std::collections::HashSet::new();
            let mut settings = AppSettings::default();
            let mut ctx = create_render_ctx(
                &mut dummy_md,
                &mut dummy_pl,
                &mut dummy_hp,
                &mut dummy_pia,
                &cables2,
                &mut dummy_ca,
                &mut dummy_ds,
                &mut dummy_suc,
                &mut selected_cable,
                &mut dummy_selection,
                &mut dummy_id,
                &[],
                &mut dummy_up,
                &mut settings,
            );
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 300.0)),
                false,
                &mut ctx,
            );

            assert!(ctx.selected_cable.is_some(), "Should select cable on click");
            assert_eq!(*ctx.selected_cable, Some(0));
        });
    });
}

#[test]
fn test_draw_module_params() {
    let ctx = Context::default();

    // Frame 1: Move to slider (approx y=75)
    let mut input = RawInput::default();
    input.events.push(Event::PointerMoved(Pos2::new(50.0, 75.0)));
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(1, 0, 0);
            let mut dummy_md = None;
            let mut dummy_pl = HashMap::new();
            let mut dummy_hp = None;
            let mut dummy_pia = false;
            let mut dummy_ca = Vec::new();
            let mut dummy_ds = None;
            let mut dummy_suc = false;
            let mut dummy_sc = None;
            let mut dummy_id = false;
            let mut dummy_up = None;
            let mut dummy_selection = std::collections::HashSet::new();
            let mut settings = AppSettings::default();
            let mut ctx = create_render_ctx(
                &mut dummy_md,
                &mut dummy_pl,
                &mut dummy_hp,
                &mut dummy_pia,
                &[],
                &mut dummy_ca,
                &mut dummy_ds,
                &mut dummy_suc,
                &mut dummy_sc,
                &mut dummy_selection,
                &mut dummy_id,
                &[],
                &mut dummy_up,
                &mut settings,
            );
            ctx.show_tooltips = true;
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 200.0)),
                false,
                &mut ctx,
            );
        });
    });

    // Frame 2: Press (Start Drag)
    let mut input = RawInput { modifiers: Modifiers::SHIFT, ..Default::default() };
    input.events.push(Event::PointerButton {
        pos: Pos2::new(50.0, 75.0),
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::SHIFT,
    });
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(1, 0, 0);
            let mut dummy_md = None;
            let mut dummy_pl = HashMap::new();
            let mut dummy_hp = None;
            let mut dummy_pia = false;
            let mut dummy_ca = Vec::new();
            let mut dummy_ds = None;
            let mut dummy_suc = false;
            let mut dummy_sc = None;
            let mut dummy_id = false;
            let mut undo_param_change = None;
            let mut dummy_selection = std::collections::HashSet::new();
            let mut settings = AppSettings::default();
            let mut ctx = create_render_ctx(
                &mut dummy_md,
                &mut dummy_pl,
                &mut dummy_hp,
                &mut dummy_pia,
                &[],
                &mut dummy_ca,
                &mut dummy_ds,
                &mut dummy_suc,
                &mut dummy_sc,
                &mut dummy_selection,
                &mut dummy_id,
                &[],
                &mut undo_param_change,
                &mut settings,
            );
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 200.0)),
                false,
                &mut ctx,
            );

            // Slider drag starts on click
            assert!(ctx.undo_param_change.is_some());
        });
    });

    // Frame 3: Drag (Change value)
    let mut input = RawInput::default();
    // Move vertically to trigger value change in Linear mode
    input.events.push(Event::PointerMoved(Pos2::new(50.0, 45.0)));
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(1, 0, 0);
            let mut dummy_md = None;
            let mut dummy_pl = HashMap::new();
            let mut dummy_hp = None;
            let mut dummy_pia = false;
            let mut dummy_ca = Vec::new();
            let mut dummy_ds = None;
            let mut dummy_suc = false;
            let mut dummy_sc = None;
            let mut is_dirty = false;
            let mut dummy_up = None;
            let mut dummy_selection = std::collections::HashSet::new();
            let mut settings = AppSettings::default();
            let mut ctx = create_render_ctx(
                &mut dummy_md,
                &mut dummy_pl,
                &mut dummy_hp,
                &mut dummy_pia,
                &[],
                &mut dummy_ca,
                &mut dummy_ds,
                &mut dummy_suc,
                &mut dummy_sc,
                &mut dummy_selection,
                &mut is_dirty,
                &[],
                &mut dummy_up,
                &mut settings,
            );
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 200.0)),
                false,
                &mut ctx,
            );

            assert!(*ctx.is_dirty);
        });
    });
}

#[test]
fn test_draw_module_ports() {
    let ctx = Context::default();
    let mut port_pos = Pos2::ZERO;

    // Frame 1: Get Layout
    let _ = ctx.run(RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 1, 1);
            let mut port_locations = HashMap::new();
            let mut dummy_md = None;
            let mut dummy_hp = None;
            let mut dummy_pia = false;
            let mut dummy_ca = Vec::new();
            let mut dummy_ds = None;
            let mut dummy_suc = false;
            let mut dummy_sc = None;
            let mut dummy_id = false;
            let mut dummy_up = None;
            let mut dummy_selection = std::collections::HashSet::new();
            let mut settings = AppSettings::default();
            let mut ctx = create_render_ctx(
                &mut dummy_md,
                &mut port_locations,
                &mut dummy_hp,
                &mut dummy_pia,
                &[],
                &mut dummy_ca,
                &mut dummy_ds,
                &mut dummy_suc,
                &mut dummy_sc,
                &mut dummy_selection,
                &mut dummy_id,
                &[],
                &mut dummy_up,
                &mut settings,
            );
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 300.0)),
                false,
                &mut ctx,
            );

            if let Some(pos) = ctx.port_locations.get(&(0, true, 0)) {
                port_pos = *pos;
            }
        });
    });

    // Frame 2: Hover Input
    let mut input = RawInput::default();
    input.events.push(Event::PointerMoved(port_pos));
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 1, 1);
            let mut dummy_pl = HashMap::new();
            let mut hovered_port = None;
            let mut dummy_md = None;
            let mut dummy_pia = false;
            let mut dummy_ca = Vec::new();
            let mut dummy_ds = None;
            let mut dummy_suc = false;
            let mut dummy_sc = None;
            let mut dummy_id = false;
            let mut dummy_up = None;
            let mut dummy_selection = std::collections::HashSet::new();
            let mut settings = AppSettings::default();
            let mut ctx = create_render_ctx(
                &mut dummy_md,
                &mut dummy_pl,
                &mut hovered_port,
                &mut dummy_pia,
                &[],
                &mut dummy_ca,
                &mut dummy_ds,
                &mut dummy_suc,
                &mut dummy_sc,
                &mut dummy_selection,
                &mut dummy_id,
                &[],
                &mut dummy_up,
                &mut settings,
            );
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 300.0)),
                false,
                &mut ctx,
            );

            assert!(ctx.hovered_port.is_some());
        });
    });

    // Frame 3: Press Input (Remove Cable)
    let cables = vec![Cable {
        from_module: 1,
        from_port: 0,
        to_module: 0,
        to_port: 0,
        color: "".to_string(),
    }];
    let mut input = RawInput::default();
    input.events.push(Event::PointerButton {
        pos: port_pos,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::default(),
    });
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 1, 1);
            let mut dummy_pl = HashMap::new();
            let mut dummy_hp = None;
            let mut dummy_pia = false;
            let mut cable_actions = Vec::new();
            let mut drag_state = None;
            let mut dummy_md = None;
            let mut dummy_suc = false;
            let mut dummy_sc = None;
            let mut dummy_id = false;
            let mut dummy_up = None;
            let mut dummy_selection = std::collections::HashSet::new();
            let mut settings = AppSettings::default();
            let mut ctx = create_render_ctx(
                &mut dummy_md,
                &mut dummy_pl,
                &mut dummy_hp,
                &mut dummy_pia,
                &cables,
                &mut cable_actions,
                &mut drag_state,
                &mut dummy_suc,
                &mut dummy_sc,
                &mut dummy_selection,
                &mut dummy_id,
                &[],
                &mut dummy_up,
                &mut settings,
            );
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 300.0)),
                false,
                &mut ctx,
            );
        });
    });

    // Frame 4: Move (Confirm Drag Start)
    let mut input = RawInput::default();
    input.events.push(Event::PointerMoved(port_pos + Vec2::new(10.0, 10.0)));
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 1, 1);
            let mut dummy_pl = HashMap::new();
            let mut dummy_hp = None;
            let mut dummy_pia = false;
            let mut cable_actions = Vec::new();
            let mut drag_state = None;
            let mut dummy_md = None;
            let mut dummy_suc = false;
            let mut dummy_sc = None;
            let mut dummy_id = false;
            let mut dummy_up = None;
            let mut dummy_selection = std::collections::HashSet::new();
            let mut settings = AppSettings::default();
            let mut ctx = create_render_ctx(
                &mut dummy_md,
                &mut dummy_pl,
                &mut dummy_hp,
                &mut dummy_pia,
                &cables,
                &mut cable_actions,
                &mut drag_state,
                &mut dummy_suc,
                &mut dummy_sc,
                &mut dummy_selection,
                &mut dummy_id,
                &[],
                &mut dummy_up,
                &mut settings,
            );
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 300.0)),
                false,
                &mut ctx,
            );

            assert!(!ctx.cable_actions.is_empty());
            assert!(ctx.drag_state.is_some());
        });
    });

    // Frame 5: Release (Drop)
    let mut input = RawInput::default();
    input.events.push(Event::PointerButton {
        pos: port_pos,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::default(),
    });
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 1, 1);
            let mut dummy_pl = HashMap::new();
            let mut dummy_hp = None;
            let mut dummy_pia = false;
            let mut cable_actions = Vec::new();
            let mut drag_state = Some(DragState {
                from_module: 1,
                from_port: 0,
                from_is_input: false,
                color: "#f3374b".to_string(),
            });
            let mut drag_success = false;
            let mut dummy_md = None;
            let mut dummy_sc = None;
            let mut dummy_id = false;
            let mut dummy_up = None;
            let mut dummy_selection = std::collections::HashSet::new();
            let mut settings = AppSettings::default();
            let mut ctx = create_render_ctx(
                &mut dummy_md,
                &mut dummy_pl,
                &mut dummy_hp,
                &mut dummy_pia,
                &[],
                &mut cable_actions,
                &mut drag_state,
                &mut drag_success,
                &mut dummy_sc,
                &mut dummy_selection,
                &mut dummy_id,
                &[],
                &mut dummy_up,
                &mut settings,
            );
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 300.0)),
                false,
                &mut ctx,
            );

            assert!(!ctx.cable_actions.is_empty());
            assert!(*ctx.drag_success);
        });
    });
}

#[test]
fn test_draw_module_is_dragged_and_bypassed() {
    let ctx = Context::default();
    let _ = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 0, 0);
            let mut dummy_md = Some(ModuleDragState { index: 0, offset: Vec2::ZERO });
            let mut dummy_pl = HashMap::new();
            let mut dummy_hp = None;
            let mut dummy_pia = false;
            let mut dummy_ca = Vec::new();
            let mut dummy_ds = None;
            let mut dummy_suc = false;
            let mut dummy_sc = None;
            let mut dummy_id = false;
            let mut dummy_up = None;
            let mut dummy_selection = std::collections::HashSet::new();
            let mut settings = AppSettings::default();
            let mut ctx = create_render_ctx(
                &mut dummy_md,
                &mut dummy_pl,
                &mut dummy_hp,
                &mut dummy_pia,
                &[],
                &mut dummy_ca,
                &mut dummy_ds,
                &mut dummy_suc,
                &mut dummy_sc,
                &mut dummy_selection,
                &mut dummy_id,
                &[],
                &mut dummy_up,
                &mut settings,
            );
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 200.0)),
                true,
                &mut ctx,
            );
        });
    });
}

#[test]
fn test_draw_module_selected_overlay() {
    let ctx = Context::default();
    let _ = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 0, 0);
            let mut dummy_md = None;
            let mut dummy_pl = HashMap::new();
            let mut dummy_hp = None;
            let mut dummy_pia = false;
            let mut dummy_ca = Vec::new();
            let mut dummy_ds = None;
            let mut dummy_suc = false;
            let mut dummy_sc = None;
            let mut dummy_id = false;
            let mut dummy_up = None;
            let mut dummy_selection = std::collections::HashSet::new();
            dummy_selection.insert(0);
            let mut settings = AppSettings::default();
            let mut ctx = create_render_ctx(
                &mut dummy_md,
                &mut dummy_pl,
                &mut dummy_hp,
                &mut dummy_pia,
                &[],
                &mut dummy_ca,
                &mut dummy_ds,
                &mut dummy_suc,
                &mut dummy_sc,
                &mut dummy_selection,
                &mut dummy_id,
                &[],
                &mut dummy_up,
                &mut settings,
            );
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 200.0)),
                false,
                &mut ctx,
            );
            assert!(ctx.selected_modules.contains(&0));
        });
    });
}

#[test]
fn test_drag_existing_cable_preserves_color() {
    let ctx = Context::default();
    let mut out_port_pos = Pos2::ZERO;

    // Frame 1: Get Layout
    let _ = ctx.run(RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 1, 1);
            let mut port_locations = HashMap::new();
            let mut dummy_md = None;
            let mut dummy_hp = None;
            let mut dummy_pia = false;
            let mut dummy_ca = Vec::new();
            let mut dummy_ds = None;
            let mut dummy_suc = false;
            let mut dummy_sc = None;
            let mut dummy_id = false;
            let mut dummy_up = None;
            let mut dummy_selection = std::collections::HashSet::new();
            let mut settings = AppSettings::default();
            let mut ctx = create_render_ctx(
                &mut dummy_md,
                &mut port_locations,
                &mut dummy_hp,
                &mut dummy_pia,
                &[],
                &mut dummy_ca,
                &mut dummy_ds,
                &mut dummy_suc,
                &mut dummy_sc,
                &mut dummy_selection,
                &mut dummy_id,
                &[],
                &mut dummy_up,
                &mut settings,
            );
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 300.0)),
                false,
                &mut ctx,
            );

            if let Some(pos) = ctx.port_locations.get(&(0, false, 0)) {
                out_port_pos = *pos;
            }
        });
    });

    // Frame 2: Remove Cable from Output
    // Existing cable with specific color
    let specific_color = "#123456".to_string();
    let cables = vec![Cable {
        from_module: 0,
        from_port: 0,
        to_module: 1,
        to_port: 0,
        color: specific_color.clone(),
    }];

    let mut input = RawInput::default();
    input.events.push(Event::PointerMoved(out_port_pos));
    input.events.push(Event::PointerButton {
        pos: out_port_pos,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::default(),
    });
    input.events.push(Event::PointerMoved(out_port_pos + Vec2::new(5.0, 5.0)));

    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 1, 1);
            let mut dummy_pl = HashMap::new();
            let mut dummy_hp = None;
            let mut dummy_pia = false;
            let mut cable_actions = Vec::new();
            let mut drag_state = None;
            let mut dummy_md = None;
            let mut dummy_suc = false;
            let mut dummy_sc = None;
            let mut dummy_id = false;
            let mut dummy_up = None;
            let mut dummy_selection = std::collections::HashSet::new();
            let mut settings =
                AppSettings { cable_colors: vec!["#FFFFFF".to_string()], ..Default::default() };

            let mut ctx = create_render_ctx(
                &mut dummy_md,
                &mut dummy_pl,
                &mut dummy_hp,
                &mut dummy_pia,
                &cables,
                &mut cable_actions,
                &mut drag_state,
                &mut dummy_suc,
                &mut dummy_sc,
                &mut dummy_selection,
                &mut dummy_id,
                &[],
                &mut dummy_up,
                &mut settings,
            );
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 300.0)),
                false,
                &mut ctx,
            );
        });
    });

    // Frame 3: Check Drag State
    let mut input = RawInput::default();
    input.events.push(Event::PointerMoved(out_port_pos + Vec2::new(10.0, 10.0)));
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 1, 1);
            let mut dummy_pl = HashMap::new();
            let mut dummy_hp = None;
            let mut dummy_pia = false;
            let mut cable_actions = Vec::new();
            let mut drag_state = None;
            let mut dummy_md = None;
            let mut dummy_suc = false;
            let mut dummy_sc = None;
            let mut dummy_id = false;
            let mut dummy_up = None;
            let mut dummy_selection = std::collections::HashSet::new();
            let mut settings = AppSettings::default();
            let mut ctx = create_render_ctx(
                &mut dummy_md,
                &mut dummy_pl,
                &mut dummy_hp,
                &mut dummy_pia,
                &cables,
                &mut cable_actions,
                &mut drag_state,
                &mut dummy_suc,
                &mut dummy_sc,
                &mut dummy_selection,
                &mut dummy_id,
                &[],
                &mut dummy_up,
                &mut settings,
            );
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 300.0)),
                false,
                &mut ctx,
            );

            if let Some(drag) = ctx.drag_state {
                assert_eq!(drag.color, specific_color, "Dragged cable should preserve color");
            } else {
                panic!("Drag state should be present");
            }
        });
    });
}

#[test]
fn test_draw_module_locked_no_drag() {
    let ctx = Context::default();

    // Frame 1: Move to position
    let mut input = RawInput::default();
    input.events.push(Event::PointerMoved(Pos2::new(50.0, 20.0)));
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 0, 0);
            let mut dummy_md = None;
            let mut dummy_pl = HashMap::new();
            let mut dummy_hp = None;
            let mut dummy_pia = false;
            let mut dummy_ca = Vec::new();
            let mut dummy_ds = None;
            let mut dummy_suc = false;
            let mut dummy_sc = None;
            let mut dummy_id = false;
            let mut dummy_up = None;
            let mut dummy_selection = std::collections::HashSet::new();
            let mut settings = AppSettings { lock_modules: true, ..Default::default() };

            let mut ctx = create_render_ctx(
                &mut dummy_md,
                &mut dummy_pl,
                &mut dummy_hp,
                &mut dummy_pia,
                &[],
                &mut dummy_ca,
                &mut dummy_ds,
                &mut dummy_suc,
                &mut dummy_sc,
                &mut dummy_selection,
                &mut dummy_id,
                &[(0, 0)],
                &mut dummy_up,
                &mut settings,
            );
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 200.0)),
                false,
                &mut ctx,
            );
        });
    });

    // Frame 2: Press
    let mut input = RawInput::default();
    input.events.push(Event::PointerButton {
        pos: Pos2::new(50.0, 20.0),
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::default(),
    });
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 0, 0);
            let mut dummy_md = None;
            let mut dummy_pl = HashMap::new();
            let mut dummy_hp = None;
            let mut dummy_pia = false;
            let mut dummy_ca = Vec::new();
            let mut dummy_ds = None;
            let mut dummy_suc = false;
            let mut dummy_sc = None;
            let mut dummy_id = false;
            let mut dummy_up = None;
            let mut dummy_selection = std::collections::HashSet::new();
            let mut settings = AppSettings { lock_modules: true, ..Default::default() };

            let mut ctx = create_render_ctx(
                &mut dummy_md,
                &mut dummy_pl,
                &mut dummy_hp,
                &mut dummy_pia,
                &[],
                &mut dummy_ca,
                &mut dummy_ds,
                &mut dummy_suc,
                &mut dummy_sc,
                &mut dummy_selection,
                &mut dummy_id,
                &[(0, 0)],
                &mut dummy_up,
                &mut settings,
            );
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 200.0)),
                false,
                &mut ctx,
            );
        });
    });

    // Frame 3: Drag
    let mut input = RawInput::default();
    input.events.push(Event::PointerMoved(Pos2::new(60.0, 30.0)));
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 0, 0);
            let mut module_drag = None;
            let mut dummy_pl = HashMap::new();
            let mut dummy_hp = None;
            let mut dummy_pia = false;
            let mut dummy_ca = Vec::new();
            let mut dummy_ds = None;
            let mut dummy_suc = false;
            let mut dummy_sc = None;
            let mut dummy_id = false;
            let mut dummy_up = None;
            let mut dummy_selection = std::collections::HashSet::new();
            let mut settings = AppSettings { lock_modules: true, ..Default::default() };

            let mut ctx = create_render_ctx(
                &mut module_drag,
                &mut dummy_pl,
                &mut dummy_hp,
                &mut dummy_pia,
                &[],
                &mut dummy_ca,
                &mut dummy_ds,
                &mut dummy_suc,
                &mut dummy_sc,
                &mut dummy_selection,
                &mut dummy_id,
                &[(0, 0)],
                &mut dummy_up,
                &mut settings,
            );
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 200.0)),
                false,
                &mut ctx,
            );

            assert!(ctx.module_drag.is_none(), "Should NOT start drag when modules are locked");
        });
    });
}
