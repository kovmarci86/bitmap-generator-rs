use bitmap_generator::ImageGenerator;
use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let generated_file_path = manifest_dir.join("generated_bitmaps.rs");

    // 1. Generate the rust code from the image resources.
    ImageGenerator::build()
        .with_input_folder("resources")
        .with_output_file(&generated_file_path)
        .with_const_name_delimiter('_')
        .build()
        .expect("Could not build generator")
        .generate()
        .expect("Failed to generate bitmaps");

    println!("Successfully generated bitmaps file at: {:?}", generated_file_path);

    // 2. Read the generated file and print its contents to verify.
    let generated_code = fs::read_to_string(&generated_file_path)
        .expect("Could not read generated file");

    println!("\n--- Content of generated_bitmaps.rs ---");
    println!("{}", generated_code);
    println!("---------------------------------------\n");

    println!("Example finished. To use the generated code in a real project,");
    println!("you would run this generator in your project's build.rs script");
    println!("and then use `include!(...)` in your `main.rs` or `lib.rs`.");
}
