use std::{fs::File, path::Path};

use scraper::{Html, Selector};

#[tokio::main]
async fn main() -> Result<(), reqwest::Error> {
    let starting_string: &str = "https://books.toscrape.com/";
    let html = scrape_url(starting_string).await?;
    let document = Html::parse_document(&html);

    let mut book_titles: Vec<String> = Vec::new();
    let mut book_prices: Vec<i32> = Vec::new();

    let links_to_check = get_links(document);

    for link in links_to_check {
        let html = scrape_url([starting_string, link.as_str()].join("").as_str()).await?;
        let document = Html::parse_document(&html);
        let title = get_title(&document);
        let price = find_price(&document);
        book_titles.push(title);
        book_prices.push(price);
    }

    let _ = create_file(book_titles, book_prices);
    Ok(())
}

pub async fn scrape_url(url: &str) -> Result<String, reqwest::Error> {
    let page_html = reqwest::get(url).await?.text().await?;

    Ok(page_html)
}

pub fn get_title(document: &Html) -> String {
    let selector = Selector::parse("h1").unwrap();
    let gotten_title = document.select(&selector).next();

    match gotten_title {
        Some(x) => x.text().collect::<String>().trim().to_string(),
        None => "null".to_string(),
    }
}

pub fn find_price(document: &Html) -> i32 {
    let selector = Selector::parse("p").unwrap();
    for found_element in document.select(&selector) {
        let found_text = found_element.text().collect::<String>();
        if !found_text.contains("€") && !found_text.contains("$") && !found_text.contains("£") {
            continue;
        }
        if found_text.len() > 10 {
            continue;
        }

        let price_string: String = found_text
            .trim()
            .chars()
            .filter(|c| c.is_numeric())
            .collect();
        let price_in_cents = price_string.parse::<i32>().unwrap();
        return price_in_cents;
    }

    return -1;
}

pub fn get_links(document: Html) -> Vec<String> {
    let mut found_links: Vec<String> = Vec::new();

    let selector = Selector::parse("a").unwrap();
    for found_a in document.select(&selector) {
        match found_a.value().attr("href") {
            Some(x) => {
                if found_links.contains(&x.to_string()) {
                    continue;
                };
                found_links.push(x.to_string());
            }
            None => {
                continue;
            }
        }
    }

    return found_links;
}

pub fn create_file(titles: Vec<String>, prices: Vec<i32>) -> std::io::Result<()> {
    let mut path_int = 1;
    while Path::new(
        &[path_int.to_string(), String::from("csv")]
            .join(".")
            .to_string(),
    )
    .exists()
    {
        path_int += 1;
    }

    let new_file = File::create(&[path_int.to_string(), String::from("csv")]
            .join(".")
            .to_string())?;

    let mut csv_file = csv::Writer::from_writer(new_file);
    csv_file.write_record(["Title", "Price"])?;

    for i in 0..titles.len() {
        csv_file.write_record([&titles[i], &prices[i].to_string()])?;
    }

    csv_file.flush()?;
    Ok(())
}
