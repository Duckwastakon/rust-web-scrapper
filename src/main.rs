mod saved_data_functions;
mod scraping_functions;

#[tokio::main]
async fn main() -> Result<(), reqwest::Error> {
    let gotten_info = saved_data_functions::read_saved_data();

    for data_line in gotten_info {
        let (product_names, product_prices) = scraping_functions::scrape_site(data_line).await;
        if (saved_data_functions::create_file(product_names, product_prices)).is_ok() {
            println!("csv file made succesfully")
        }
    }

    Ok(())
}
