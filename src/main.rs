use std::{env, ffi::OsStr, path::Path, process};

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

    println!("Is valid file: {}", &is_valid_file);
    println!("Type: {:?}", &file_type);
}
