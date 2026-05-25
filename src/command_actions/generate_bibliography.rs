use crate::BibliographyStyles;

pub fn generate_bibliography(style: &BibliographyStyles, output_file: &Option<String>) {
    println!(
        "Style: {}, Output file: {}",
        style,
        output_file.clone().unwrap_or("".to_string())
    );
    todo!();
}
