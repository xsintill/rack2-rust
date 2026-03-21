fn draw_mixer(
    ui: &mut egui::Ui,
    i: usize,
    module: &mut dyn rack2_plugin_api::Module,
    ctx: &mut RenderContext,
) {
    let num_channels = 8;
    ui.horizontal(|ui| {
        for ch in 0..num_channels {
            ui.vertical(|ui| {
                ui.set_width(30.0 * ctx.zoom);
                
                // Label
                let mut label = module.get_string_param(ch);
                if ui.add(egui::TextEdit::singleline(&mut label).desired_width(30.0 * ctx.zoom)).changed() {
                    module.set_string_param(ch, label);
                }
                
                ui.add_space(5.0 * ctx.zoom);
                
                // Ports: L In, R In, Vol CV, Pan CV
                ui.label("L");
                draw_port_jack(ui, i, ch, true, module, ctx);
                ui.label("R");
                draw_port_jack(ui, i, ch + num_channels, true, module, ctx);
                ui.label("V");
                draw_port_jack(ui, i, ch + num_channels * 2, true, module, ctx);
                ui.label("P");
                draw_port_jack(ui, i, ch + num_channels * 3, true, module, ctx);
                
                ui.add_space(5.0 * ctx.zoom);
                
                // Pan Knob
                ui.label("Pan");
                draw_param_knob(ui, i, ch + num_channels, module, ctx);
                
                ui.add_space(5.0 * ctx.zoom);
                
                // Fader & Meter
                ui.horizontal(|ui| {
                    // Fader (Vertical Slider)
                    let mut val = module.get_param(ch);
                    if ui.add(egui::Slider::new(&mut val, 0.0..=1.0).vertical().show_value(false).clamp_to_range(true)).changed() {
                        module.set_param(ch, val);
                    }
                    
                    // Meter L
                    let meter_l = module.get_light(ch);
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(5.0 * ctx.zoom, 100.0), egui::Sense::hover());
                    ui.painter().rect_filled(rect, 0.0, egui::Color32::from_gray(30));
                    let h_l = rect.height() * meter_l.clamp(0.0, 1.0);
                    let fill_rect_l = egui::Rect::from_min_max(
                        egui::pos2(rect.min.x, rect.max.y - h_l),
                        rect.max,
                    );
                    ui.painter().rect_filled(fill_rect_l, 0.0, egui::Color32::GREEN);

                    // Meter R
                    let meter_r = module.get_light(ch + num_channels);
                    let (rect_r, _) = ui.allocate_exact_size(egui::vec2(5.0 * ctx.zoom, 100.0), egui::Sense::hover());
                    ui.painter().rect_filled(rect_r, 0.0, egui::Color32::from_gray(30));
                    let h_r = rect_r.height() * meter_r.clamp(0.0, 1.0);
                    let fill_rect_r = egui::Rect::from_min_max(
                        egui::pos2(rect_r.min.x, rect_r.max.y - h_r),
                        rect_r.max,
                    );
                    ui.painter().rect_filled(fill_rect_r, 0.0, egui::Color32::GREEN);
                });
                
                ui.add_space(5.0 * ctx.zoom);
                
                // Mute button
                let mute_val = module.get_param(ch + num_channels * 2);
                let mute_color = if mute_val > 0.5 { egui::Color32::RED } else { egui::Color32::from_gray(100) };
                if ui.add(egui::Button::new(egui::RichText::new("M").color(mute_color))).clicked() {
                    module.set_param(ch + num_channels * 2, 1.0);
                    module.set_param(ch + num_channels * 2, 0.0);
                }
                
                // Solo button
                let solo_val = module.get_param(ch + num_channels * 3);
                let solo_color = if solo_val > 0.5 { egui::Color32::GREEN } else { egui::Color32::from_gray(100) };
                if ui.add(egui::Button::new(egui::RichText::new("S").color(solo_color))).clicked() {
                    module.set_param(ch + num_channels * 3, 1.0);
                    module.set_param(ch + num_channels * 3, 0.0);
                }
            });
            ui.separator();
        }
        
        // Master Section
        ui.vertical(|ui| {
            ui.set_width(40.0 * ctx.zoom);
            ui.label("MASTER");
            ui.add_space(10.0 * ctx.zoom);
            
            ui.label("L Out");
            draw_port_jack(ui, i, 0, false, module, ctx);
            ui.add_space(10.0 * ctx.zoom);
            
            ui.label("R Out");
            draw_port_jack(ui, i, 1, false, module, ctx);
        });
    });
}
