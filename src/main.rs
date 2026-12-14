use scraper::{Html, Selector};

#[tokio::main]
async fn main() -> Result<(), reqwest::Error> {
    let starting_string: &str = "https://books.toscrape.com/";
    let html = scrape_url(starting_string).await?;
    let document = Html::parse_document(&html);

    let links_to_check = get_links(document);
    println!("{:?}", links_to_check);

    //let title = get_title(document);
    //println!("book title: {:?}", title);

    for link in links_to_check {
        let html = scrape_url([starting_string, link.as_str()].join("").as_str()).await?;
        let document = Html::parse_document(&html);
        let title = get_title(&document);
        let price = find_price(&document);
        println!("{}", title);
        println!("{}", price);
    }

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
    for found_element in document.select(&selector){
        let found_text = found_element.text().collect::<String>();
        if !found_text.contains("€") && !found_text.contains("$") && !found_text.contains("£") {continue;}
        println!("{}", found_text);
        println!("{}", found_text.len());
        if found_text.len() > 10 {continue;}
        
        println!("{}", found_text);
        //let price_string = found_text.fil
        let price = found_text.parse::<f64>().unwrap();
        println!("{}", price);
    }

    return -1;
}

pub fn get_links(document: Html) -> Vec<String> {
    let mut found_links: Vec<String> = Vec::new();

    let selector = Selector::parse("a").unwrap();
    for found_a in document.select(&selector) {
        match found_a.value().attr("href") {
            Some(x) => {
                if found_links.contains(&x.to_string()) {continue};
                found_links.push(x.to_string());
            },
            None => {continue;}
        }
    };

    return found_links;
}
