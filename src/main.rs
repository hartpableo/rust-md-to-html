use std::{
    env,
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
    process,
};

use pulldown_cmark::Options;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Not enough arguments");
        process::exit(1);
    }

    let target_md: &Path = Path::new(&args[1]);
    // let is_valid_file: bool = target_md.is_file();
    let file_stem = &target_md.file_stem().unwrap();
    let file_type: &OsStr = &target_md.extension().unwrap();

    if &file_type.to_os_string() != "md" {
        println!("Target file must be markdown (.md)");
        process::exit(1);
    }

    let md_content: String =
        fs::read_to_string(&target_md).expect("Was not able to read the target file");

    let mut options: Options = Options::empty();
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_HEADING_ATTRIBUTES);

    let parser = pulldown_cmark::Parser::new_ext(&md_content.as_str(), options);
    let mut html_output = String::new();

    pulldown_cmark::html::push_html(&mut html_output, parser);

    let mut output_file = PathBuf::from(&file_stem);
    output_file.set_extension("html");

    let mut final_html = String::from(format!(
        r#"
<!doctype html>
<html lang="en" dir="ltr">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0, minimum-scale=1.0">
  <meta http-equiv="X-UA-Compatible" content="ie=edge">
  <link rel="preconnect" href="https://fonts.googleapis.com">
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
  <link href="https://fonts.googleapis.com/css2?family=Fira+Sans:ital,wght@0,100;0,200;0,300;0,400;0,500;0,600;0,700;0,800;0,900;1,100;1,200;1,300;1,400;1,500;1,600;1,700;1,800;1,900&display=swap" rel="stylesheet">
  <title>{}</title>
  <style>
        body {{font-family: "Fira Sans", sans-serif; max-width: 68.75rem; margin: 2rem auto 4rem; line-height: 1.5;}}
        :where(h1, h2, h3, h4, h5, h6) {{letter-spacing: 0.02em}}
        :where(table, th, td) {{border: 1px solid #000;}}
        :where(th, td) {{padding: .25em;}}
        :where(blockquote) {{padding: 1rem 2.5rem; border: 5px solid rgba(0, 0, 0, .57); margin: 0 1rem; background-color: rgba(0, 0, 0, .05); break-inside: avoid; page-break-inside: avoid;}}
  </style>
</head>
"#,
        &file_stem.display()
    ));
    final_html.push_str(&html_output);
    final_html.push_str(r#"</body></html>"#);

    let _ = fs::write(&output_file, &final_html).map_err(|err| err.to_string());

    println!(
        "==== Markdown converted and saved to {} ====",
        &output_file.display()
    );
    // println!("Is valid file: {}", &is_valid_file);
    // println!("Type: {:?}", &file_type);
    // println!("Markdown content: {}", &md_content);
    // println!("HTML: {}", &html_output);
}
