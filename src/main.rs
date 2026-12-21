use egui::{Color32, FontFamily, FontId, TextStyle, TextWrapMode, Ui, ViewportBuilder};

mod saved_data_functions;
mod scraping_functions;

#[derive(Default)]
struct App {
    saved_data: Vec<Vec<String>>,
    site_url: String,
    container_class: String,
    name_class: String,
    price_class: String,
    current_page: String,
    showing_export: bool,
    scraping: Option<tokio::task::JoinHandle<()>>,
    scrape_progress: f32,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        set_ui_style(ui);
        set_ui_visuals(ui);

        self.saved_data = saved_data_functions::read_saved_data();
        if self.scraping.is_some() {
            self.scrape_progress += 0.001 * (1.0 - self.scrape_progress);
            ui.request_repaint();
        }else if self.scrape_progress < 1.0 {
            self.scrape_progress += 0.01;
            ui.request_repaint();
        }

        egui::Panel::top("top panel").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    if ui.button("home").clicked() {
                        self.current_page = String::from("home");
                    }
                    if ui.button("results").clicked() {
                        self.current_page = String::from("results");
                    }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("close").clicked() {
                        ui.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    if ui.button("export data").clicked() {
                        self.showing_export = true;
                    }
                });
            });
        });

        if self.current_page == String::from("home") || self.current_page == String::new() {
            egui::CentralPanel::default().show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                        ui.heading("Welcome to the product scraper");
                        ui.collapsing("add new site to scrape", |ui| {
                            ui.vertical_centered_justified(|ui| {
                                ui.label("sites url");
                                ui.text_edit_singleline(&mut self.site_url);
                                ui.label("all product container class");
                                ui.text_edit_singleline(&mut self.container_class);
                                ui.label("product name class");
                                ui.text_edit_singleline(&mut self.name_class);
                                ui.label("product price class");
                                ui.text_edit_singleline(&mut self.price_class);
                                ui.horizontal(|ui| {
                                    if ui.button("clear").clicked() {
                                        self.site_url.clear();
                                        self.container_class.clear();
                                        self.name_class.clear();
                                        self.price_class.clear();
                                    };
                                    if ui.button("save").clicked() {
                                        if self.site_url.len() <= 5
                                            || self.container_class.len() <= 0
                                            || self.name_class.len() <= 0
                                            || self.price_class.len() <= 0
                                        {
                                            return;
                                        }

                                        saved_data_functions::create_new_site_scrape(
                                            self.site_url.clone(),
                                            self.container_class.clone(),
                                            self.name_class.clone(),
                                            self.price_class.clone(),
                                        );

                                        self.site_url.clear();
                                        self.container_class.clear();
                                        self.name_class.clear();
                                        self.price_class.clear();
                                    }
                                })
                            });
                        });
                        ui.collapsing("saved sites to scrape", |ui| {
                            for site in self.saved_data.clone() {
                                ui.horizontal(|ui| {
                                    if ui.button("remove").clicked() {
                                        saved_data_functions::delete_entry(&site[0]);
                                    }
                                    ui.label(&site[0]);
                                });
                            }
                        });

                        if self
                            .scraping
                            .as_ref()
                            .is_some_and(|task| task.is_finished())
                        {
                            self.scraping = None;
                        }

                        if !self.scraping.is_some() && self.scrape_progress >= 1.0 {
                            if ui
                                .add_sized([280.0, 40.0], egui::Button::new("scrape"))
                                .clicked()
                            {
                                self.scrape_progress = 0.0;
                                self.scraping = Some(tokio::spawn(async move {
                                    scrape().await;
                                }))
                            }
                        } else {
                            ui.add(egui::ProgressBar::new(self.scrape_progress));
                        }
                    });
                });
            });
        }

        if self.showing_export {
            egui::Window::new("Export").show(ui, |ui| {
                egui::Panel::top("top panel").show(ui, |ui| {
                    if ui.button("close").clicked() {
                        self.showing_export = false;
                    }
                });
                ui.label("exporting");
            });
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_resizable(false)
            .with_inner_size([800.0, 560.0]),
        ..Default::default()
    };

    eframe::run_native(
        "web scraper",
        options,
        Box::new(|_cc| Ok(Box::<App>::default())),
    )
}

fn set_ui_style(ui: &mut Ui) {
    let style = ui.style_mut();
    style.wrap_mode = Some(TextWrapMode::Truncate);
    style.text_styles = [
        (TextStyle::Heading, FontId::new(30.0, FontFamily::Monospace)),
        (TextStyle::Body, FontId::new(15.0, FontFamily::Monospace)),
        (TextStyle::Button, FontId::new(24.0, FontFamily::Monospace)),
        (TextStyle::Small, FontId::new(8.0, FontFamily::Monospace)),
    ]
    .into();
}

fn set_ui_visuals(ui: &mut Ui) {
    let ui_visuals = ui.visuals_mut();
    ui_visuals.override_text_color = Some(Color32::from_rgb(255, 255, 255));
}

async fn scrape() {
    let gotten_info = saved_data_functions::read_saved_data();

    for data_line in gotten_info {
        let (product_names, product_prices) = scraping_functions::scrape_site(data_line).await;
        saved_data_functions::save_scraped_data(product_names, product_prices)
    }
}
