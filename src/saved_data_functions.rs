use std::{fs::{self, File, OpenOptions, create_dir_all}, io::{Read, Write}, path::Path};

pub fn read_saved_data() -> Vec<Vec<String>> {
    let mut data_file = get_file("saved_data.txt");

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

pub fn save_scraped_data(titles: Vec<String>, prices: Vec<i32>) {
    let current_time: String = chrono::Local::now().to_rfc2822().split(' ').filter(|split_str| !split_str.contains("+")).collect();
    println!("{:?}", current_time);
    let file_path: String = [String::from("results/"), current_time, String::from(".csv")].join("");

    create_dir_all("results").unwrap();
    let new_file = OpenOptions::new().write(true).append(true).create(true).open(file_path).unwrap();
    
    println!("{:?}", new_file);

    let mut csv_file = csv::Writer::from_writer(new_file);
    csv_file.write_record(["Title", "Price"]).unwrap();

    for i in 0..titles.len() {
        csv_file.write_record([&titles[i], &prices[i].to_string()]).unwrap();
    }
}

pub fn create_new_site_scrape(link: String, container_class: String, name_class: String, price_class: String) {
    let mut data_file = get_file("saved_data.txt");

    let line_data = [link.trim(), container_class.trim(), price_class.trim(), name_class.trim()].join(",");
    writeln!(data_file, "{:}", line_data).unwrap();
}

pub fn get_file(file_name: &str) -> File {
    let binding = String::from(file_name);
    let file_path = Path::new(&binding);

    if file_path.exists() {
        return OpenOptions::new().write(true).append(true).read(true).open(file_path).unwrap();
    }

    return File::create(file_path).expect("will always make a new file");
}

pub fn delete_entry(entry_name: &str) {
    let mut data_file = get_file("saved_data.txt");
    let mut temp_file = get_file("saved_data.txt.temp");

    let mut data_string = String::new();
    data_file.read_to_string(&mut data_string).unwrap();

    for line in data_string.lines() {
        if line.split(",").next().unwrap() == entry_name {continue;}

        writeln!(temp_file, "{:}", line).unwrap();
    }

    fs::rename("saved_data.txt.temp", "saved_data.txt").unwrap();
}