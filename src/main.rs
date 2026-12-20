use std::option;

use egui::{CentralPanel, ViewportBuilder};

mod saved_data_functions;
mod scraping_functions;

#[derive(Default)]
struct App {

}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        CentralPanel::default().show(ui, |ui| ui.heading("hello"));
    }
}

#[tokio::main]
async fn main() {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default().with_resizable(true).with_inner_size([360.0, 180.0]),
        ..Default::default()
    };

    eframe::run_native("web scraper", options, Box::new(|_cc| Ok(Box::<App>::default())));
    /* let gotten_info = saved_data_functions::read_saved_data();

    for data_line in gotten_info {
        let (product_names, product_prices) = scraping_functions::scrape_site(data_line).await;
        if (saved_data_functions::save_scraped_data(product_names, product_prices)).is_ok() {
            println!("csv file made succesfully")
        }
    }*/
}
