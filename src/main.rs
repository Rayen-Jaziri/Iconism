use std::path::Path;
use std::env;

fn main() {
    println!("hello world!");
    
    let args: Vec<String> = env::args().collect();
    let img_path = args[1].trim();
    let output_path = Path::new(&img_path).parent().unwrap().to_str().unwrap();
    let name = Path::new(&img_path).file_stem().unwrap().to_str().unwrap();


    let mut icon_dir = ico::IconDir::new(ico::ResourceType::Icon);

    let file = std::fs::File::open(img_path).unwrap();
    let image = ico::IconImage::read_png(file).unwrap();
    icon_dir.add_entry(ico::IconDirEntry::encode(&image).unwrap());

    let file = std::fs::File::create(format!("{}/{}.ico", output_path,  name)).unwrap();
    icon_dir.write(file).unwrap();

    let _delete = std::fs::remove_file(img_path);
    println!("done.")
}
