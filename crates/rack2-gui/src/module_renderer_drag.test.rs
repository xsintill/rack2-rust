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
fn test_port_drag_with_modifiers() {
    let ctx = Context::default();
    let mut out_port_pos = Pos2::ZERO;

    // Frame 1: Get Layout
    let _ = ctx.run(RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 0, 1);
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
            let mut render_ctx = create_render_ctx(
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
                &mut render_ctx,
            );

            if let Some(pos) = render_ctx.port_locations.get(&(0, false, 0)) {
                out_port_pos = *pos;
            }
        });
    });

    let cables = vec![Cable {
        from_module: 0,
        from_port: 0,
        to_module: 1,
        to_port: 0,
        color: "".to_string(),
    }];

    // Test dragging WITHOUT Ctrl (should disconnect existing cable)
    let mut input = RawInput::default();
    input.events.push(Event::PointerMoved(out_port_pos));
    input.events.push(Event::PointerButton {
        pos: out_port_pos,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::default(), // No modifiers
    });
    input.events.push(Event::PointerMoved(out_port_pos + Vec2::new(5.0, 5.0)));

    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 0, 1);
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
            let mut render_ctx = create_render_ctx(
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
                &mut render_ctx,
            );
        });
    });

    // Frame 3: Continue Drag
    let mut input = RawInput::default();
    input.events.push(Event::PointerMoved(out_port_pos + Vec2::new(10.0, 10.0)));
    let mut remove_action_found = false;
    let mut drag_started = false;

    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 0, 1);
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
            let mut render_ctx = create_render_ctx(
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
                &mut render_ctx,
            );

            if let Some(CableAction::Remove(_)) = cable_actions.first() {
                remove_action_found = true;
            }
            if let Some(drag) = drag_state {
                // Dragging the anchored end (to_module, since we clicked from_module)
                assert_eq!(drag.from_module, 1);
                assert_eq!(drag.from_port, 0);
                assert!(drag.from_is_input);
                drag_started = true;
            }
        });
    });

    assert!(remove_action_found, "Should remove existing cable when dragging without Ctrl");
    assert!(drag_started, "Drag state should be set");

}

#[test]
fn test_port_drag_with_ctrl_modifier() {
    let ctx = Context::default();
    let mut out_port_pos = Pos2::ZERO;

    // Frame 1: Get Layout
    let _ = ctx.run(RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 0, 1);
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
            let mut render_ctx = create_render_ctx(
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
                &mut render_ctx,
            );

            if let Some(pos) = render_ctx.port_locations.get(&(0, false, 0)) {
                out_port_pos = *pos;
            }
        });
    });

    let cables = vec![Cable {
        from_module: 0,
        from_port: 0,
        to_module: 1,
        to_port: 0,
        color: "".to_string(),
    }];

    // Frame 1: Move to position
    let mut input = RawInput::default();
    input.modifiers.ctrl = true;
    input.modifiers.command = true;
    input.events.push(Event::PointerMoved(out_port_pos));
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 0, 1);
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
            let mut render_ctx = create_render_ctx(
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
                &mut render_ctx,
            );
        });
    });

    // Frame 2: Press
    let mut input = RawInput::default();
    input.modifiers.ctrl = true;
    input.modifiers.command = true;
    input.events.push(Event::PointerButton {
        pos: out_port_pos,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers { ctrl: true, command: true, ..Default::default() },
    });
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 0, 1);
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
            let mut render_ctx = create_render_ctx(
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
                &mut render_ctx,
            );
        });
    });

    let mut remove_action_found_with_ctrl = false;
    let mut drag_started_with_ctrl = false;
    let mut drag_state_capture = None;

    // Frame 3: Drag
    let mut input = RawInput::default();
    input.modifiers.ctrl = true;
    input.modifiers.command = true;
    input.events.push(Event::PointerMoved(out_port_pos + Vec2::new(10.0, 10.0)));

    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 0, 1);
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
            let mut render_ctx = create_render_ctx(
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
            
            ui.input_mut(|i| i.modifiers.ctrl = true);

            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 300.0)),
                false,
                &mut render_ctx,
            );

            if let Some(CableAction::Remove(_)) = cable_actions.first() {
                remove_action_found_with_ctrl = true;
            }
            if let Some(drag) = drag_state {
                drag_state_capture = Some(drag.clone());
            }
        });
    });

    if let Some(drag) = drag_state_capture {
        assert_eq!(drag.from_module, 0);
        assert_eq!(drag.from_port, 0);
        assert!(!drag.from_is_input);
        drag_started_with_ctrl = true;
    }

    assert!(!remove_action_found_with_ctrl, "Should NOT remove existing cable when dragging with Ctrl");
    assert!(drag_started_with_ctrl, "Drag state should be set with Ctrl");
}
#[test]
fn test_port_hover_and_click_coverage() {
    let ctx = Context::default();
    let mut out_port_pos = Pos2::ZERO;

    let _ = ctx.run(RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 0, 1);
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
            let mut render_ctx = create_render_ctx(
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
                &mut render_ctx,
            );
            if let Some(pos) = render_ctx.port_locations.get(&(0, false, 0)) {
                out_port_pos = *pos;
            }
        });
    });

    let cables = vec![Cable {
        from_module: 0,
        from_port: 0,
        to_module: 1,
        to_port: 0,
        color: "".to_string(),
    }];

    // Hover frame
    let mut input = RawInput::default();
    input.events.push(Event::PointerMoved(out_port_pos));
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 0, 1);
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
            let mut render_ctx = create_render_ctx(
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
            render_ctx.halo_brightness = 1.0;
            render_ctx.show_tooltips = true;
            draw_module(
                ui,
                0,
                &mut module,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 300.0)),
                false,
                &mut render_ctx,
            );
        });
    });

    // Click frame
    let mut input = RawInput::default();
    input.events.push(Event::PointerButton {
        pos: out_port_pos,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::default(),
    });
    input.events.push(Event::PointerButton {
        pos: out_port_pos,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::default(),
    });
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut module = MockModule::new(0, 0, 1);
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
            let mut render_ctx = create_render_ctx(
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
                &mut render_ctx,
            );
        });
    });
}

#[test]
fn test_draw_mixer_coverage() {
    let ctx = Context::default();
    let mut module = rack2_dsp::mixer::Mixer::new();
    
    let _ = ctx.run(RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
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
            let mut render_ctx = create_render_ctx(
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
                Rect::from_min_size(Pos2::ZERO, Vec2::new(300.0, 300.0)),
                false,
                &mut render_ctx,
            );
        });
    });
}
