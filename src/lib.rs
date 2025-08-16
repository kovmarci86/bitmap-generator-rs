use std::fs;
use std::path::PathBuf;
use image::GenericImageView;

pub struct ImageGenerator {
    input_folder: PathBuf,
    output_file: PathBuf,
    const_name_delimiter: Option<char>,
}

pub struct ImageGeneratorBuilder {
    input_folder: Option<PathBuf>,
    output_file: Option<PathBuf>,
    const_name_delimiter: Option<char>,
}

impl Default for ImageGeneratorBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl ImageGeneratorBuilder {
    pub fn new() -> Self {
        Self {
            input_folder: None,
            output_file: None,
            const_name_delimiter: None,
        }
    }

    pub fn with_input_folder(mut self, path: impl Into<PathBuf>) -> Self {
        self.input_folder = Some(path.into());
        self
    }

    pub fn with_output_file(mut self, path: impl Into<PathBuf>) -> Self {
        self.output_file = Some(path.into());
        self
    }

    pub fn with_const_name_delimiter(mut self, delimiter: char) -> Self {
        self.const_name_delimiter = Some(delimiter);
        self
    }

    pub fn build(self) -> Result<ImageGenerator, String> {
        Ok(ImageGenerator {
            input_folder: self.input_folder.ok_or("Input folder not set")?,
            output_file: self.output_file.ok_or("Output file not set")?,
            const_name_delimiter: self.const_name_delimiter,
        })
    }
}

impl ImageGenerator {
    pub fn build() -> ImageGeneratorBuilder {
        ImageGeneratorBuilder::new()
    }

    pub fn generate(self) -> Result<(), String> {
        let mut rust_code = String::new();

        let bitmap_struct_def = "
pub struct Bitmap {
    width: u32,
    height: u32,
    data: &'static [u8],
    name: &'static str,
    file_name: &'static str,
}

impl Bitmap {
    pub const fn width(&self) -> u32 { self.width }
    pub const fn height(&self) -> u32 { self.height }
    pub const fn data(&self) -> &'static [u8] { self.data }
    pub const fn name(&self) -> &'static str { self.name }
    pub const fn file_name(&self) -> &'static str { self.file_name }
}

impl core::fmt::Debug for Bitmap {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct(\"Bitmap\")
            .field(\"width\", &self.width)
            .field(\"height\", &self.height)
            .field(\"name\", &self.name)
            .field(\"file_name\", &self.file_name)
            .finish()
    }
}
";
        rust_code.push_str(bitmap_struct_def);

        let entries = fs::read_dir(&self.input_folder)
            .map_err(|e| format!("Failed to read input folder: {}", e))?;

        for entry in entries {
            let entry = entry.map_err(|e| format!("Failed to read directory entry: {}", e))?;
            let path = entry.path();
            if path.is_file() {
                let file_stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .ok_or_else(|| format!("Could not get file stem for {:?}", path))?;

                let const_name = if let Some(delimiter) = self.const_name_delimiter {
                    file_stem.split(delimiter).next().unwrap_or(file_stem)
                } else {
                    file_stem
                }.to_uppercase();

                let data_const_name = format!("{}_DATA", const_name);

                let image = image::open(&path).map_err(|e| format!("Failed to open image {:?}: {}", path, e))?;
                let (width, height) = image.dimensions();
                let bitmap_data = image.to_luma8();

                // Create a new packed bitmap from the source data.
                // It assumes each byte in `bitmap_data` is a pixel (0 = off, >0 = on).
                let mut packed_data = Vec::with_capacity((bitmap_data.len() + 7) / 8);
                let mut current_byte = 0u8;
                let mut bit_position = 0u8;

                for &pixel in bitmap_data.iter() {
                    // Set the bit if the pixel is "on". Bits are packed from MSB to LSB.
                    if pixel > 0 {
                        current_byte |= 1 << (7 - bit_position);
                    }
                    bit_position += 1;

                    // When a byte is full, push it to the vector and reset.
                    if bit_position == 8 {
                        packed_data.push(current_byte);
                        current_byte = 0;
                        bit_position = 0;
                    }
                }

                // Push the final byte if it's partially filled (if pixel count is not a multiple of 8).
                if bit_position > 0 {
                    packed_data.push(current_byte);
                }

                // Generate the Rust array code from the new packed data.
                let mut data_array_code = String::new();
                data_array_code.push_str(&format!(
                    "pub const {}: [u8; {}] = [\n",
                    data_const_name,
                    packed_data.len(),
                ));

                // Format the array with 16 bytes per line for readability.
                for chunk in packed_data.chunks(16) {
                    data_array_code.push_str("    ");
                    for &byte in chunk {
                        data_array_code.push_str(&format!("0x{:02X}, ", byte));
                    }
                    data_array_code.push_str("\n");
                }
                data_array_code.push_str("];\n\n");
                rust_code.push_str(&data_array_code);

                let original_file_name = path.file_name().unwrap().to_str().unwrap();
                let bitmap_instance_code = format!(
                    "pub const {}: Bitmap = Bitmap {{
    width: {},
    height: {},
    data: &{},
    name: \"{}\",
    file_name: \"{}\",
}};

",
                    const_name,
                    width,
                    height,
                    data_const_name,
                    const_name,
                    original_file_name
                );
                rust_code.push_str(&bitmap_instance_code);
            }
        }

        fs::write(&self.output_file, rust_code)
            .map_err(|e| format!("Failed to write to output file: {}", e))?;

        println!("cargo:rerun-if-changed={}", self.input_folder.display());
        Ok(())
    }
}
