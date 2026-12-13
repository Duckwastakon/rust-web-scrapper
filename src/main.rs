#[tokio::main]
async fn main() -> Result<(), reqwest::Error> {
    scrape_url("https://books.toscrape.com/").await?;
    Ok(())
}

pub async fn scrape_url(url: &str) -> Result<String, reqwest::Error> {
    let body = reqwest::get(url)
        .await?
        .text()
        .await?;

    println!("body = {body:?}");
    Ok(body)
}
