use std::{fs::{File, OpenOptions}, io::{self, Read, Write}, path::Path, vec};

pub fn read_saved_data() -> Vec<Vec<String>> {
    let mut data_file = get_data_file();

    let mut content = String::new();
    data_file.read_to_string(&mut content).unwrap();

    let mut saved_data: Vec<Vec<String>> = Vec::new();

    for line in content.lines() {
        let mut split_vec: Vec<String> = Vec::new();

        for var in line.split(","){
            split_vec.push(var.to_string());
        }

        saved_data.push(split_vec);
    }

    return saved_data;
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
    
    Ok(())
}

pub fn delete_site_scrape() -> std::io::Result<()> {
    println!("Choose a site to delete");

    let mut data_file = get_data_file();

    let mut file_to_string = String::new();
    data_file.read_to_string(&mut file_to_string)?;

    println!("{}", file_to_string);
    Ok(())
}

pub fn create_new_site_scrape() {
    println!("enter new site to scrape");
    let mut link = String::new();
    io::stdin().read_line(&mut link).expect("Error from getting site link");
    if link.len() <= 1 {
        println!("empty link");
    }
    println!("enter div class to look for all products");
    let mut div_element = String::new();
    io::stdin().read_line(&mut div_element).expect("Error from getting div element");
    if div_element.len() <= 1 {
        println!("empty div, all <a> will be searched");
    }
    println!("enter div class to find price");
    let mut div_price = String::new();
    io::stdin().read_line(&mut div_price).expect("Error from getting div price");
    if div_price.len() <= 1 {
        println!("empty price, will find first currency symbol");
    }
    println!("enter div class to find product name");
    let mut div_name = String::new();
    io::stdin().read_line(&mut div_name).expect("Error from getting div name");
    if div_name.len() <= 1 {
        println!("empty name, will find first <h1> text");
    }
    println!("enter nickname for the scraper");
    let mut nickname = String::new();
    io::stdin().read_line(&mut nickname).expect("Error from getting div name");
    if nickname.len() <= 1 {
        println!("empty nickname, will use full link");
    }

    let mut data_file = get_data_file();

    let line_data = [nickname.trim(), link.trim(), div_element.trim(), div_price.trim(), div_name.trim()].join(",");
    let _ = writeln!(data_file, "{:}", line_data);
    println!("new site to scrape has been added");
}

pub fn get_data_file() -> File {
    let binding = String::from("scrape_data.txt");
    let file_path = Path::new(&binding);

    if file_path.exists() {
        return OpenOptions::new().write(true).append(true).read(true).open(file_path).expect("file always will exsist");
    }
    return File::create(file_path).expect("will always make a new file");
}