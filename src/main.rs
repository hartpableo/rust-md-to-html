use std::{env, ffi::OsStr, fs, path::Path, process};

use pulldown_cmark::Options;

fn main() {
    let args: Vec<String> = env::args().collect();

    // println!("Length: {}", args.len());

    if args.len() < 2 {
        println!("Not enough arguments");
        process::exit(1);
    }

    let target_md: &Path = Path::new(&args[1]);
    let is_valid_file: bool = target_md.is_file();
    let file_type: &OsStr = target_md.extension().unwrap();

    if &file_type.to_os_string() != "md" {
        println!("Target file must be markdown (.md)");
        process::exit(1);
    }

    let md_content: String =
        fs::read_to_string(&target_md).expect("Was not able to read the target file");

    let mut options: Options = Options::empty();
    options.insert(Options::ENABLE_STRIKETHROUGH);

    let parser = pulldown_cmark::Parser::new_ext(&md_content.as_str(), options);
    let mut html_output = String::new();

    pulldown_cmark::html::push_html(&mut html_output, parser);

    println!("Is valid file: {}", &is_valid_file);
    println!("Type: {:?}", &file_type);
    println!("Markdown content: {}", &md_content);
    println!("HTML: {}", &html_output);
}
