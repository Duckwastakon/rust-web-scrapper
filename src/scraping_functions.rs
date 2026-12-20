use scraper::{Html, Selector};

pub async fn scrape_site(search_data: Vec<String>) -> (Vec<String>, Vec<i32>) {
    let html = get_pages_html(&search_data[0]).await.unwrap();

    let document = Html::parse_document(&html);

    let mut product_names: Vec<String> = Vec::new();
    let mut product_prices: Vec<i32> = Vec::new();

    let links_to_check = get_links(document, &search_data[1]);

    println!("{:?}", links_to_check);

    /*for link in links_to_check {
        let html = get_pages_html(&link).await.unwrap();
        let document = Html::parse_document(&html);
        let title = get_title(&document);
        let price = find_price(&document);
        product_names.push(title);
        product_prices.push(price);
    }*/

    return (product_names, product_prices);
}

pub async fn get_pages_html(url: &str) -> Result<String, reqwest::Error> {
    let page_html = reqwest::get(url).await?.text().await?;

    Ok(page_html)
}

pub fn get_links(document: Html, link_class: &str) -> Vec<String> {
    let mut found_links: Vec<String>;

    let selector = Selector::parse(&[&".", link_class].join("")).unwrap();
    found_links = find_links_by_class(&document, &selector);

    if found_links.len() <= 0{
        found_links = find_links_in_container(&document, &selector);
    }

    if found_links.len() <= 0 {println!("Failed to find product pages")}

    return found_links;
}

pub fn find_links_by_class(document: &Html, selector: &Selector) -> Vec<String> {
    let mut found_links: Vec<String> = Vec::new();

    for found_element in document.select(&selector) {
        match found_element.value().attr("href") {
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

pub fn find_links_in_container(document: &Html, selector: &Selector) -> Vec<String> {
    let mut found_links: Vec<String> = Vec::new();

    let container = document.select(selector).next();

    if container == None {return found_links;}

    let a_selector = Selector::parse("a").unwrap();

    for found_a in container.unwrap().select(&a_selector) {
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
