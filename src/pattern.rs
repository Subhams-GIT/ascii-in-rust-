use std::fs;

use image::GenericImageView;

use crate::char_set;
use crate::cli::CharSet;
use crate::resize;

pub fn pattern(charset: CharSet, path: String, width: u32, height: u32) {
    resize::resize_grayscale(path, width, height);

    let total_set = match charset {
        CharSet::Block => char_set::BLOCK,
        CharSet::Chinese => char_set::CHINESE,
        CharSet::Default => char_set::DEFAULT,
        CharSet::Emoji => char_set::EMOJI,
        CharSet::Russian => char_set::RUSSIAN,
        CharSet::Slight => char_set::SLIGHT,
    };

    let image = image::open("output.jpeg").unwrap();
    let (width, height) = image.dimensions();

    // Pass 1: find brightness range
    let mut min = 255u8;
    let mut max = 0u8;

    for y in 0..height {
        for x in 0..width {
            let brightness = image.get_pixel(x, y)[0];

            min = min.min(brightness);
            max = max.max(brightness);
        }
    }

    println!("brightness range: {}..{}", min, max);

    let mut output = String::new();

    // Pass 2: generate ASCII art
    for y in 0..height {
        for x in 0..width {
            let brightness = image.get_pixel(x, y)[0];

            let normalized = if max == min {
                0.0
            } else {
                (brightness - min) as f32 / (max - min) as f32
            };

            let max_index = total_set.len() - 1;

            let index =
                (normalized * max_index as f32).round() as usize;

            // invert: dark -> dense chars
            let index = max_index - index;

            output.push_str(total_set[index]);
        }

        output.push('\n');
    }

    fs::write("ascii.txt", output).unwrap();
}