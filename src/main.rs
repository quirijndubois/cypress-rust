use genpdf::{elements, fonts};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load font family
    let font_family = fonts::from_files("./fonts", "open-sans/OpenSans", None, )
        .expect("Failed to load font family");

    // Create a new document
    let mut doc = genpdf::Document::new(font_family);

    // Set a title and margins
    doc.set_title("My PDF Example");

    let mut decorator = genpdf::SimplePageDecorator::new();
    decorator.set_margins(10);
    doc.set_page_decorator(decorator);

    // Add text content
    doc.push(elements::Paragraph::new("Hello from Rust PDF!"));
    doc.push(elements::Paragraph::new("Here is another paragraph."));

    // Render the document to a file
    doc.render_to_file("output.pdf")?;

    println!("PDF generated successfully!");
    Ok(())
}
