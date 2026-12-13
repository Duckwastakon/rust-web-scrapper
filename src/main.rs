use scraper::{Html, Selector};

#[tokio::main]
async fn main() -> Result<(), reqwest::Error> {
    let html =
        scrape_url("https://quotes.toscrape.com/")
            .await?;
    let document = Html::parse_document(&html);

    let title = get_title(document);
    println!("book title: {:?}", title);

    Ok(())
}

pub async fn scrape_url(url: &str) -> Result<String, reqwest::Error> {
    let page_html = reqwest::get(url).await?.text().await?;

    Ok(page_html)
}

pub fn get_title(document: Html) -> String {
    let selector = Selector::parse("h1").unwrap();
    let gotten_title = document.select(&selector).next();

    match gotten_title {
        Some(x) => x.text().collect::<String>().trim().to_string(),
        None => "null".to_string(),
    }
}
