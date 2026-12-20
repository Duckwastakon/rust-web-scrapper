use csv::StringRecord;
use scraper::{ElementRef, Html, Selector, selector};

pub async fn scrape_site(search_data: Vec<String>) -> (Vec<String>, Vec<i32>) {
    let html = get_pages_html(&search_data[0]).await.unwrap();

    let document = Html::parse_document(&html);

    let mut product_names: Vec<String> = Vec::new();
    let mut product_prices: Vec<i32> = Vec::new();

    let links_to_check = get_links(document, &search_data[1]);

    println!("{:?}", links_to_check);

    for link in links_to_check {
        println!("{:?}", link);
        let html = get_pages_html(&[&search_data[0], link.as_str()].join("/")).await.unwrap();
        let document = Html::parse_document(&html);
        let title = get_title(&document, &search_data[3]);
        let price = find_price(&document, &search_data[2]);

        if title == "null" || price == -1 {continue;}
        
        println!("{:?}", title);
        println!("{}", price);

        product_names.push(title);
        product_prices.push(price);
    }

    return (product_names, product_prices);
}

pub async fn get_pages_html(url: &str) -> Result<String, reqwest::Error> {
    let page_html = reqwest::get(url).await?.text().await?;

    Ok(page_html)
}

pub fn get_links(document: Html, link_class: &str) -> Vec<String> {
    let found_links: Vec<String>;

    let selector = Selector::parse(&[&".", link_class].join("")).unwrap();
    
    found_links = find_links_in_container(&document, &selector);

    if found_links.len() <= 0 {println!("Failed to find product pages")}

    return found_links;
}

pub fn _find_links_by_class(document: &Html, selector: &Selector) -> Vec<String> {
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

    for container in document.select(&selector) {
        found_links = get_link_from_element(found_links, container);
    }

    println!("{:?}", found_links);

    return found_links;
}

pub fn get_link_from_element(mut found_links: Vec<String>, container: ElementRef<'_>) -> Vec<String> {
    let a_selector = Selector::parse("a").unwrap();

    for found_a in container.select(&a_selector) {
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

pub fn get_title(document: &Html, object_class: &str) -> String {
    let selector = Selector::parse(&[".", object_class].join("")).unwrap();
    for possible_title in document.select(&selector) {
        if possible_title.value().name() == "h1" || possible_title.value().name() == "p" {
            return possible_title.text().collect::<String>().trim().to_string();
        }

        let found_text = find_title(possible_title);

        if found_text.len() >= 3 {return found_text;}
    }

    return String::from("null");
}

pub fn find_title(container: ElementRef<'_>) -> String {
    let selector = Selector::parse("h1").unwrap();

    for found_h1 in container.select(&selector) {
        return found_h1.text().collect::<String>().trim().to_string();
    }

    return String::from("");
}

pub fn find_price(document: &Html, object_class: &str) -> i32 {
    let selector = Selector::parse(&[".", object_class].join("")).unwrap();
    for possible_element in document.select(&selector) {
        let element_text = possible_element.text().collect::<String>();
        if !element_text.contains("€") && !element_text.contains("$") && !element_text.contains("£") {
            continue;
        }

        let price_string: String = element_text
            .trim()
            .chars()
            .filter(|c| c.is_numeric())
            .collect();
        let price_in_cents = price_string.parse::<i32>().unwrap();
        return price_in_cents;
    }

    return -1;
}
