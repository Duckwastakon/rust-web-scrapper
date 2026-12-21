use egui::{FontFamily, FontId, TextStyle, Ui, ViewportBuilder};

mod saved_data_functions;
mod scraping_functions;

#[derive(Default)]
struct App {
    saved_data: Vec<Vec<String>>,
    site_url: String,
    container_class: String,
    name_class: String,
    price_class: String,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        set_ui_style(ui);

        self.saved_data = saved_data_functions::read_saved_data();

        ui.horizontal(|ui| {
            ui.menu_button("menu", |ui| {
                ui.label("text");
                if ui.button("close").clicked() {
                    ui.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
        });

        ui.vertical_centered_justified(|ui| {
            ui.heading("Welcome to the scraper 9000");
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
            ui.collapsing("saved sites", |ui| {
                for site in self.saved_data.clone() {
                    ui.horizontal(|ui| {
                        if ui.button("remove").clicked() {
                            saved_data_functions::delete_entry(&site[0]);
                        }
                        ui.label(&site[0]);
                    });
                }
            });

            if ui.button("scrape").clicked() {
                tokio::spawn(async move {
                    scrape().await;
                });
            }
        });
    }
}

#[tokio::main]
async fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_resizable(true)
            .with_inner_size([360.0, 180.0]),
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
    style.text_styles = [
        (TextStyle::Heading, FontId::new(30.0, FontFamily::Monospace)),
        (TextStyle::Body, FontId::new(15.0, FontFamily::Monospace)),
        (TextStyle::Button, FontId::new(24.0, FontFamily::Monospace)),
        (TextStyle::Small, FontId::new(8.0, FontFamily::Monospace)),
    ]
    .into();
}

async fn scrape() {
    let gotten_info = saved_data_functions::read_saved_data();

    for data_line in gotten_info {
        let (product_names, product_prices) = scraping_functions::scrape_site(data_line).await;
        if (saved_data_functions::save_scraped_data(product_names, product_prices)).is_ok() {
            println!("csv file made succesfully")
        }
    }
}
