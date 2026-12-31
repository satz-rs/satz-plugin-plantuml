#[path = "src/languages.rs"]
mod languages;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    satz_wit::build::Plugin::builder(env!("CARGO_PKG_NAME"))
        .diagram(languages::LANGUAGES)
        .named("request_plantuml_image")
        .settings()
        .build()
}
